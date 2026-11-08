//! The default selection groups and their options: radio buttons, check lists, tab
//! bars, and segmented controls.
//!
//! A group and its options are separate elements: the options are the children of the
//! group's main slot, each a [`SelectionOption`] whose look follows the group's style
//! (the element layer gives the options the group's style).  Mutual exclusion is the
//! group's business: when an option of a one-of group reports that it was selected,
//! the group turns the previously selected option off (found through
//! [`ElementWidget::get_value`]) and reports that too.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use ratatui::style::Modifier;
use retrace::flex::ErrorReporter;
use retrace::prop_value::PropValue;
use retrace::protocol::{ElementId, INPUT_VALUE, SLOT_MAIN};
use retrace::standard_elements::{
    IFACE_SELECTION_GROUP, IFACE_SELECTION_OPTION, PROP_VALUE, SLOT_LABEL,
};

use super::control::{Control, activates, is_enabled, is_focusable};
use super::field::{FieldParts, LabelPos};
use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::text::{longest_line, render_wrapped, slot_text, wrapped_height, wrapped_width};
use super::theme::Theme;
use crate::constraints::{SizeConstraint, covering, item_height, item_width, sum};
use crate::container::Children;
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    SlotItem, TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The look of a [`SelectionGroup`] and its options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionVariant {
    /// One option at a time, as a column of `(●) Label` lines.
    Radio,
    /// Any number of options, as a column of `[x] Label` lines.
    Checklist,
    /// One option at a time, as a row of tabs divided by rules, with the selected tab
    /// emphasized and open to the content below.  The bar spans the width it is given.
    Tabs,
    /// One option at a time, as a row of segments with the selected one filled.
    Segmented,
}

impl SelectionVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "radio" => Self::Radio,
            "checklist" => Self::Checklist,
            "tabs" => Self::Tabs,
            "segmented" => Self::Segmented,
            _ => return None,
        })
    }

    /// The direction the options are laid out in.
    fn direction(self) -> Direction {
        match self {
            Self::Radio | Self::Checklist => Direction::Vertical,
            Self::Tabs | Self::Segmented => Direction::Horizontal,
        }
    }

    /// Whether only one option can be selected at a time.
    fn exclusive(self) -> bool {
        self != Self::Checklist
    }

    /// The cells between options unless the `gap` property says.
    fn default_gap(self) -> u16 {
        match self {
            Self::Radio | Self::Checklist => 0,
            Self::Tabs | Self::Segmented => 1,
        }
    }
}

//=============================================================================
// The group
//=============================================================================

/// A selection group: the text of its [`label`](SLOT_LABEL) slot above its options
/// (the children of its main slot), laid out as the [`SelectionVariant`] says, with
/// the `gap`, `justify`, and `align` properties applying as in a row or column.
///
/// Input goes to the options.  In a one-of group, when an option reports that the user
/// selected it, the group turns off every other option that was on and reports each as
/// that option's value.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct SelectionGroup {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: SelectionVariant,
    children: Children,
    constraints: Mutex<ItemConstraints>,
}

impl SelectionGroup {
    /// Create the group for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: SelectionVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            children: Children::new(),
            constraints: Mutex::default(),
        })
    }

    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    fn label(&self) -> String {
        slot_text(&self.base, SLOT_LABEL)
    }

    fn layout_options(&self) -> LinearLayoutOptions {
        LinearLayoutOptions {
            direction: self.variant.direction(),
            gap: self
                .base
                .get_gap_prop()
                .unwrap_or_else(|| self.variant.default_gap()),
            justify: self.base.get_justify_prop().unwrap_or_default(),
            align: self.base.get_align_prop().unwrap_or_default(),
        }
    }

    /// The rows under the options: one for the rule of a tab bar.
    fn footer_height(&self) -> u16 {
        u16::from(self.variant == SelectionVariant::Tabs)
    }

    /// The label's and the options' areas when the element is rendered into `area`.
    fn areas(&self, area: Rect) -> (Rect, Rect) {
        let inner = inner_area(&self.base, area);
        let label_h = wrapped_height(&self.label(), inner.width).min(inner.height);
        let footer = self.footer_height().min(inner.height - label_h);
        (
            Rect::new(inner.x, inner.y, inner.width, label_h),
            Rect::new(
                inner.x,
                inner.y + label_h,
                inner.width,
                inner.height - label_h - footer,
            ),
        )
    }

    /// The option widgets among the children.
    fn options(&self) -> Vec<Arc<dyn ElementWidget>> {
        child_elements(&self.items())
    }

    /// After routing input to the options: if one of them reported being selected and
    /// only one may be, turn the others off and report them.  Returns whether that
    /// changed an option's layout.
    fn enforce_exclusion<E>(&self, event: &mut WidgetEvent<E>) -> bool {
        if !self.variant.exclusive() {
            return false;
        }
        let options = self.options();
        let selected = event.inputs.iter().find_map(|(id, input)| {
            matches!(input, WidgetInput::Value(name, PropValue::Bool(true)) if *name == INPUT_VALUE)
                .then_some(*id)
        });
        let Some(selected) = selected else {
            return false;
        };
        if !options.iter().any(|o| o.id() == selected) {
            return false;
        }
        // The options turned off are reported before the one turned on, so that the
        // application never sees two selected.
        let at = event
            .inputs
            .iter()
            .position(|(id, _)| *id == selected)
            .unwrap_or(event.inputs.len());
        let mut off_inputs = Vec::new();
        let mut changed = false;
        for option in options {
            if option.id() == selected || !is_selected(&option) {
                continue;
            }
            let off = PropValue::Bool(false);
            changed |= option.set_prop(PROP_VALUE, &off);
            off_inputs.push((option.id(), WidgetInput::Value(INPUT_VALUE, off)));
        }
        event.inputs.splice(at..at, off_inputs);
        changed
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && ElementWidgetImpl::child_layout_changed(self)
    }
}

impl ElementWidgetImpl for SelectionGroup {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        self.children.retain(&self.options());
        changed
    }

    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let widths: Vec<SizeConstraint> = self
                .items()
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            let options = self.layout_options();
            let along = match options.direction {
                Direction::Horizontal => {
                    sum(&widths).with_margin(0, options.gaps_between(widths.len()))
                }
                Direction::Vertical => covering(&widths),
            };
            let content = covering(&[wrapped_width(&self.label()), along]);
            // A tab bar spans whatever it is given, so that its rule runs across.
            let content = if self.variant == SelectionVariant::Tabs {
                SizeConstraint::new(content.min, u16::MAX, content.grow.max(1.0))
            } else {
                content
            };
            self.constraints.lock().widths = widths;
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let inner = inner_width(&self.base, width);
            let label = wrapped_height(&self.label(), inner);
            let options = self.layout_options();
            let mut constraints = self.constraints.lock();
            let widths: Vec<u16> = match options.direction {
                Direction::Horizontal => options.allocate(inner, &constraints.widths).1,
                Direction::Vertical => options.extents_across(inner, &constraints.widths),
            };
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let along = match options.direction {
                Direction::Horizontal => covering(&heights),
                Direction::Vertical => {
                    sum(&heights).with_margin(0, options.gaps_between(heights.len()))
                }
            };
            constraints.heights = heights;
            outer_height(&self.base, along.with_margin(label, self.footer_height()))
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let theme = &self.theme;
        let (label, options) = self.areas(area);
        render_wrapped(&self.label(), label, buf, theme.heading);
        let constraints = self.constraints.lock().clone();
        let rendered = render_linear(
            &self.items(),
            &constraints,
            self.layout_options(),
            options,
            buf,
        );
        if self.variant == SelectionVariant::Tabs && options.height > 0 {
            // Dividers between the tabs, and a rule below them that the selected tab
            // opens through.
            let symbols = &theme.symbols;
            for pair in rendered.windows(2) {
                let (_, left) = &pair[0];
                let (_, right) = &pair[1];
                for x in left.right()..right.x {
                    for y in options.top()..options.bottom() {
                        buf.set_stringn(x, y, symbols.tab_divider, 1, theme.border);
                    }
                }
            }
            let inner = inner_area(&self.base, area);
            let rule_y = options.bottom();
            if rule_y < inner.bottom() {
                let open = rendered.iter().find_map(|(option, rect)| {
                    is_selected(option).then_some((rect.left(), rect.right()))
                });
                for x in inner.left()..inner.right() {
                    let symbol = match open {
                        Some((left, _)) if x + 1 == left => symbols.tab_open_left,
                        Some((_, right)) if x == right => symbols.tab_open_right,
                        Some((left, right)) if x >= left && x < right => " ",
                        _ => symbols.rule,
                    };
                    buf.set_stringn(x, rule_y, symbol, 1, theme.border);
                }
            }
        }
        self.children.rendered(options, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        let (_, options) = self.areas(area);
        self.children
            .focus_center(options)
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        let (_, options) = self.areas(area);
        self.children.focus_cursor(options)
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = self.children.route_key(event) | self.enforce_exclusion(event);
        self.after_routing(changed)
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let changed = self.children.route_mouse(event) | self.enforce_exclusion(event);
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let changed =
            self.children
                .route_focus(&self.options(), Some(self.variant.direction()), event);
        self.after_routing(changed)
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let changed = self.children.route_resize(&self.options(), event);
        self.after_routing(changed)
    }
}

/// Whether an option (or any element) reports a true value: an option that is
/// selected.
fn is_selected(option: &Arc<dyn ElementWidget>) -> bool {
    option
        .get_value()
        .is_some_and(|value| value.as_bool() == Some(true))
}

//=============================================================================
// The options
//=============================================================================

/// An option of a [`SelectionGroup`]: a Boolean input whose [`value`](PROP_VALUE)
/// property says whether it is selected, drawn as the group's [`SelectionVariant`]
/// says.  A radio button or check list item has its label to the right (unless its
/// `label_pos` property says otherwise) and any help and error text below; a tab or
/// segment shows only its label.
///
/// Enter, Space, or a left mouse press selects it (or, in a check list, toggles it),
/// reported as its value if the application listens for it.  It can take the focus
/// when it is enabled and the application listens for anything.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct SelectionOption {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: SelectionVariant,
    control: Control,
}

impl SelectionOption {
    /// Create the option for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: SelectionVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            control: Control::new(),
        })
    }

    /// Whether the option is selected: its `value` property.
    pub fn value(&self) -> bool {
        self.base.prop(PROP_VALUE).as_bool().unwrap_or(false)
    }

    /// Whether the option is drawn as a line with a glyph and a label, rather than
    /// just a label.
    fn is_line(&self) -> bool {
        matches!(
            self.variant,
            SelectionVariant::Radio | SelectionVariant::Checklist
        )
    }

    fn parts(&self) -> FieldParts {
        FieldParts::of(&self.base, &self.theme, LabelPos::Right)
    }

    /// The glyph of a line option.
    fn glyph(&self) -> String {
        let symbols = &self.theme.symbols;
        match (self.variant, self.value()) {
            (SelectionVariant::Radio, true) => format!("({})", symbols.radio_on),
            (SelectionVariant::Radio, false) => format!("({})", symbols.radio_off),
            (_, true) => format!("[{}]", symbols.checked),
            (_, false) => format!("[{}]", symbols.unchecked),
        }
    }

    /// The text of a tab or segment: the label with a space on either side.
    fn segment(&self) -> String {
        format!(" {} ", slot_text(&self.base, SLOT_LABEL))
    }

    /// The control's area when the element is rendered into `area`: the glyph of a
    /// line option, or the whole of a tab or segment.
    fn control_area(&self, area: Rect) -> Rect {
        let inner = inner_area(&self.base, area);
        if self.is_line() {
            let control = self.parts().areas(inner, 3).control;
            Rect::new(
                control.x,
                control.y,
                control.width.min(3),
                control.height.min(1),
            )
        } else {
            inner
        }
    }

    /// The user activated the option: select it (or toggle it in a check list), and
    /// report the value.
    fn activate<E>(&self, event: &mut WidgetEvent<E>) {
        if !is_enabled(&self.base) {
            return;
        }
        let value = if self.variant.exclusive() {
            if self.value() {
                event.consume();
                return;
            }
            true
        } else {
            !self.value()
        };
        let value = PropValue::Bool(value);
        self.base.store_prop(PROP_VALUE, &value);
        if self.base.listens_for(INPUT_VALUE) {
            event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
        } else {
            event.consume();
        }
    }
}

impl ElementWidgetImpl for SelectionOption {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn get_value(&self) -> Option<PropValue<'static>> {
        Some(PropValue::Bool(self.value()))
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let content = if self.is_line() {
                self.parts().width(SizeConstraint::fixed(3))
            } else {
                SizeConstraint::fixed(longest_line(&self.segment()))
            };
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let content = if self.is_line() {
                self.parts()
                    .height(inner_width(&self.base, width), |_| SizeConstraint::fixed(1))
            } else {
                SizeConstraint::fixed(1)
            };
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let theme = &self.theme;
        let enabled = is_enabled(&self.base);
        let focused = enabled && self.control.is_focused();
        let inner = inner_area(&self.base, area);
        if self.is_line() {
            let control = self.parts().render(theme, inner, buf, enabled, 3);
            let control = Rect::new(
                control.x,
                control.y,
                control.width.min(3),
                control.height.min(1),
            );
            if control.is_empty() {
                return;
            }
            let style = if !enabled {
                theme.dim
            } else if self.value() {
                theme.accent
            } else {
                theme.text
            };
            buf.set_stringn(
                control.x,
                control.y,
                self.glyph(),
                usize::from(control.width),
                style,
            );
            if focused {
                buf.set_style(control, theme.focus);
            }
        } else {
            if inner.is_empty() {
                return;
            }
            let style = match (enabled, self.value(), self.variant) {
                (false, _, _) => theme.dim,
                (true, true, SelectionVariant::Segmented) => {
                    theme.accent.add_modifier(Modifier::REVERSED)
                }
                (true, true, _) => theme.selected,
                (true, false, _) => theme.text,
            };
            let line = Rect::new(inner.x, inner.y, inner.width, 1);
            buf.set_stringn(
                line.x,
                line.y,
                self.segment(),
                usize::from(line.width),
                style,
            );
            buf.set_style(line, style);
            if focused {
                buf.set_style(line, theme.focus);
            }
        }
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        rect_center(self.control_area(area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if activates(&event.event) {
            self.activate(event);
        }
        false
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        if self
            .control
            .handle_press(&self.base, is_focusable(&self.base), event)
        {
            self.activate(event);
        }
        false
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        self.control
            .handle_focus(&self.base, is_focusable(&self.base), event);
        false
    }
}

/// Register the selection group styles, `radio`, `checklist`, `tabs`, and
/// `segmented`, and the option of each.
pub fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("radio", SelectionVariant::Radio),
        ("checklist", SelectionVariant::Checklist),
        ("tabs", SelectionVariant::Tabs),
        ("segmented", SelectionVariant::Segmented),
    ] {
        let group_theme = theme.clone();
        host.register(
            IFACE_SELECTION_GROUP,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                SelectionGroup::new(id, iface, style, errors, group_theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
        let option_theme = theme.clone();
        host.register(
            IFACE_SELECTION_OPTION,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                SelectionOption::new(id, iface, style, errors, option_theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
