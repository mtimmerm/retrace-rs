//! The default Boolean inputs: a check box, a switch, and a tri-state toggle.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Position, Rect};
use retrace_core::{
    ElementId, ErrorReporter, IFACE_BOOLEAN_INPUT, INPUT_VALUE, MSG_FOCUS, PROP_VALUE, PropValue,
};

use super::control::{Control, activates, is_enabled, is_focusable};
use super::field::{FieldParts, LabelPos};
use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::theme::Theme;
use crate::ElementWidgetControlContext;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The look of a [`BooleanInput`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanVariant {
    /// `[x]` or `[ ]`; `[-]` with no value.  Activating it checks or unchecks it.
    Checkbox,
    /// A knob at the right when on, `(  ●)`, or the left when off, `(○  )`; in the
    /// middle with no value.  Activating it switches it.
    Switch,
    /// `[x]`, `[ ]`, or `[?]` with no value.  Activating it cycles through the three.
    Toggle,
}

impl BooleanVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "checkbox" => Self::Checkbox,
            "switch" => Self::Switch,
            "toggle" => Self::Toggle,
            _ => return None,
        })
    }
}

/// A Boolean input: a control showing its [`value`](PROP_VALUE) property (true, false,
/// or null for none), with the label beside it (to the right unless the `label_pos`
/// property says otherwise) and any help and error text below.
///
/// Enter, Space, or a left mouse press changes the value as the [`BooleanVariant`]
/// says, and reports it as the element's value if the application listens for it.
/// The control can take the focus when it is enabled and the application listens for
/// anything.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct BooleanInput {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: BooleanVariant,
    control: Control,
}

impl BooleanInput {
    /// Create the input for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: BooleanVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            control: Control::new(),
        })
    }

    /// The current value: the `value` property, as set by the application or the user.
    pub fn value(&self) -> Option<bool> {
        self.base.prop(PROP_VALUE).as_bool()
    }

    fn parts(&self) -> FieldParts {
        FieldParts::of(&self.base, &self.theme, LabelPos::Right)
    }

    /// The control's text.
    fn glyph(&self) -> String {
        let symbols = &self.theme.symbols;
        match (self.variant, self.value()) {
            (BooleanVariant::Checkbox | BooleanVariant::Toggle, Some(true)) => {
                format!("[{}]", symbols.checked)
            }
            (BooleanVariant::Checkbox | BooleanVariant::Toggle, Some(false)) => {
                format!("[{}]", symbols.unchecked)
            }
            (BooleanVariant::Checkbox, None) => format!("[{}]", symbols.indeterminate),
            (BooleanVariant::Toggle, None) => "[?]".to_owned(),
            (BooleanVariant::Switch, Some(true)) => format!("(  {})", symbols.switch_on),
            (BooleanVariant::Switch, Some(false)) => format!("({}  )", symbols.switch_off),
            (BooleanVariant::Switch, None) => format!("( {} )", symbols.switch_unset),
        }
    }

    /// The control's width: that of its glyph.
    fn glyph_width(&self) -> u16 {
        match self.variant {
            BooleanVariant::Checkbox | BooleanVariant::Toggle => 3,
            BooleanVariant::Switch => 5,
        }
    }

    /// The control's area when the element is rendered into `area`.
    fn control_area(&self, area: Rect) -> Rect {
        let control = self
            .parts()
            .areas(inner_area(&self.base, area), self.glyph_width())
            .control;
        Rect::new(
            control.x,
            control.y,
            control.width.min(self.glyph_width()),
            control.height.min(1),
        )
    }

    /// The value after the user activates the control.
    fn next_value(&self) -> Option<bool> {
        match (self.variant, self.value()) {
            (BooleanVariant::Toggle, None) => Some(true),
            (BooleanVariant::Toggle, Some(true)) => Some(false),
            (BooleanVariant::Toggle, Some(false)) => None,
            (_, value) => Some(!value.unwrap_or(false)),
        }
    }

    /// The user activated the control: change the value and report it.
    fn activate<E>(&self, event: &mut WidgetEvent<E>) {
        if !is_enabled(&self.base) {
            return;
        }
        let value = PropValue::from(self.next_value());
        self.base.store_prop(PROP_VALUE, &value);
        if self.base.listens_for(INPUT_VALUE) {
            event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
        }
    }
}

impl ElementWidgetImpl for BooleanInput {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn get_value(&self) -> Option<PropValue<'static>> {
        self.value().map(PropValue::Bool)
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let content = self
                .parts()
                .width(SizeConstraint::fixed(self.glyph_width()));
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let content = self
                .parts()
                .height(inner_width(&self.base, width), |_| SizeConstraint::fixed(1));
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let enabled = is_enabled(&self.base);
        let inner = inner_area(&self.base, area);
        let control = self
            .parts()
            .render(&self.theme, inner, buf, enabled, self.glyph_width());
        let control = Rect::new(
            control.x,
            control.y,
            control.width.min(self.glyph_width()),
            control.height.min(1),
        );
        if control.is_empty() {
            return;
        }
        let style = if enabled {
            self.theme.text
        } else {
            self.theme.dim
        };
        buf.set_stringn(
            control.x,
            control.y,
            self.glyph(),
            usize::from(control.width),
            style,
        );
        if enabled && self.control.is_focused() {
            buf.set_style(control, self.theme.focus);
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

    fn handle_control_message(
        &self,
        ctx: &mut ElementWidgetControlContext,
        name: &str,
        value: &PropValue<'_>,
    ) {
        let _ = value;
        if name == MSG_FOCUS && is_focusable(&self.base) {
            ctx.request_focus();
        }
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        self.control
            .handle_focus(&self.base, is_focusable(&self.base), event);
        false
    }
}

/// Register the Boolean input styles: `checkbox`, `switch`, and `toggle`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("checkbox", BooleanVariant::Checkbox),
        ("switch", BooleanVariant::Switch),
        ("toggle", BooleanVariant::Toggle),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_BOOLEAN_INPUT,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                BooleanInput::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
