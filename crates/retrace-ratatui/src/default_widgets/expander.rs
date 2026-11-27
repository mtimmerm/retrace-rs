//! The default expander: a header line that shows or hides the content below it.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use retrace_core::{
    ElementId, ErrorReporter, IFACE_EXPANDER, INPUT_COLLAPSE, INPUT_EXPAND, PROP_EXPANDED,
    SLOT_LABEL, SLOT_MAIN,
};

use super::control::{Control, activates, is_enabled, is_focusable};
use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::text::{render_wrapped, slot_text, wrapped_height, wrapped_width};
use super::theme::Theme;
use crate::constraints::{SizeConstraint, covering, item_height, item_width, sum};
use crate::container::Children;
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    FocusEventKind, SlotItem, TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The columns the content is indented by, under the header's marker.
const INDENT: u16 = 2;

/// An expander: a header line, the marker and the text of its [`label`](SLOT_LABEL)
/// slot, above the children of its main slot, which are laid out as a column, indented,
/// and shown only while its [`expanded`](PROP_EXPANDED) property is true.
///
/// The header can take the focus when the element is enabled and the application
/// listens for anything; Enter or Space then toggles the content, Right shows it, and
/// Left hides it, as does a left mouse press on the header, each reported as an
/// [`INPUT_EXPAND`] or [`INPUT_COLLAPSE`] event if the application listens for it.
/// The content's children take the focus after the header.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct Expander {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    control: Control,
    children: Children,
    constraints: Mutex<ItemConstraints>,
    /// The header's area when last rendered, for telling what a mouse press hit.
    last_header: Mutex<Rect>,
}

impl Expander {
    /// Create the expander for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            control: Control::new(),
            children: Children::new(),
            constraints: Mutex::default(),
            last_header: Mutex::default(),
        })
    }

    /// Whether the content is shown.
    pub fn is_expanded(&self) -> bool {
        self.base.prop(PROP_EXPANDED).as_bool().unwrap_or(false)
    }

    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// The header text: the marker and the label.
    fn header(&self) -> String {
        let symbols = &self.theme.symbols;
        let marker = if self.is_expanded() {
            symbols.expanded
        } else {
            symbols.collapsed
        };
        format!("{marker} {}", slot_text(&self.base, SLOT_LABEL))
    }

    fn layout_options(&self) -> LinearLayoutOptions {
        LinearLayoutOptions {
            direction: Direction::Vertical,
            gap: self.base.get_gap_prop().unwrap_or(0),
            justify: self.base.get_justify_prop().unwrap_or_default(),
            align: self.base.get_align_prop().unwrap_or_default(),
        }
    }

    /// The header's and the content's areas when the element is rendered into `area`.
    fn areas(&self, area: Rect) -> (Rect, Rect) {
        let inner = inner_area(&self.base, area);
        let header_h = wrapped_height(&self.header(), inner.width)
            .max(1)
            .min(inner.height);
        let header = Rect::new(inner.x, inner.y, inner.width, header_h);
        let indent = INDENT.min(inner.width);
        let content = Rect::new(
            inner.x + indent,
            inner.y + header_h,
            inner.width - indent,
            inner.height - header_h,
        );
        (header, content)
    }

    /// Show or hide the content, if that is a change, and report it if listened for.
    /// Returns whether the layout changed.
    fn set_expanded<E>(&self, expanded: bool, event: &mut WidgetEvent<E>) -> bool {
        if !is_enabled(&self.base) || expanded == self.is_expanded() {
            return false;
        }
        self.base.store_prop(PROP_EXPANDED, &expanded.into());
        let name = if expanded {
            INPUT_EXPAND
        } else {
            INPUT_COLLAPSE
        };
        if self.base.listens_for(name) {
            event.send(self.base.id(), WidgetInput::Event(name), true);
        } else {
            event.consume();
        }
        self.base.invalidate_constraints()
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }

    /// The content's children, in tab order; none while the content is hidden.
    fn focusable_children(&self) -> Vec<Arc<dyn ElementWidget>> {
        if self.is_expanded() {
            child_elements(&self.items())
        } else {
            Vec::new()
        }
    }
}

impl ElementWidgetImpl for Expander {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        self.children.retain(&child_elements(&self.items()));
        changed
    }

    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let widths: Vec<SizeConstraint> = self
                .items()
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            let content = covering(&[
                wrapped_width(&self.header()),
                covering(&widths).with_margin(INDENT, 0),
            ]);
            self.constraints.lock().widths = widths;
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let inner = inner_width(&self.base, width);
            let header = wrapped_height(&self.header(), inner).max(1);
            let options = self.layout_options();
            let mut constraints = self.constraints.lock();
            let widths = options.extents_across(inner.saturating_sub(INDENT), &constraints.widths);
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let content = if self.is_expanded() {
                let gaps = options.gaps_between(heights.len());
                sum(&heights).with_margin(header, gaps)
            } else {
                SizeConstraint::fixed(header)
            };
            constraints.heights = heights;
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let (header, content) = self.areas(area);
        *self.last_header.lock() = header;
        let enabled = is_enabled(&self.base);
        let style = if enabled {
            self.theme.text
        } else {
            self.theme.dim
        };
        render_wrapped(&self.header(), header, buf, style);
        if enabled && self.control.is_focused() {
            buf.set_style(header, self.theme.focus);
        }
        if !self.is_expanded() {
            self.children.rendered(content, Vec::new());
            return;
        }
        let constraints = self.constraints.lock().clone();
        let rendered = render_linear(
            &self.items(),
            &constraints,
            self.layout_options(),
            content,
            buf,
        );
        self.children.rendered(content, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        let (header, content) = self.areas(area);
        if self.control.is_focused() {
            return rect_center(header);
        }
        self.children
            .focus_center(content)
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        let (_, content) = self.areas(area);
        self.children.focus_cursor(content)
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if !self.control.is_focused() {
            let changed = self.children.route_key(event);
            return self.after_routing(changed);
        }
        let key = event.event;
        let expanded = self.is_expanded();
        match key.code {
            _ if activates(&key) => self.set_expanded(!expanded, event),
            KeyCode::Right if !expanded => self.set_expanded(true, event),
            KeyCode::Left if expanded => self.set_expanded(false, event),
            _ => false,
        }
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let point = Position::new(event.event.column, event.event.row);
        if self.last_header.lock().contains(point) {
            let had_focus = self.children.has_focus();
            let pressed = self
                .control
                .handle_press(&self.base, is_focusable(&self.base), event);
            if pressed && event.focus && had_focus {
                // The header took the focus from the content.
                let mut blur = WidgetEvent::new(FocusEvent::new(FocusEventKind::Blur, point, None));
                blur.focus = true;
                self.children.route_focus(
                    &self.focusable_children(),
                    Some(Direction::Vertical),
                    &mut blur,
                );
                event.inputs.append(&mut blur.inputs);
            }
            if pressed {
                let expanded = self.is_expanded();
                return self.set_expanded(!expanded, event);
            }
            return false;
        }
        let was_header = self.control.is_focused();
        let changed = self.children.route_mouse(event);
        if was_header && event.focus {
            // A child took the focus from the header.
            let mut blur = WidgetEvent::new(FocusEvent::new(FocusEventKind::Blur, point, None));
            blur.focus = true;
            self.control.handle_focus(&self.base, false, &mut blur);
            event.inputs.append(&mut blur.inputs);
        }
        event.focus = self.control.is_focused() || self.children.has_focus();
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        use FocusEventKind::*;
        let children = self.focusable_children();
        let focusable = is_focusable(&self.base);
        let mut changed = false;
        if event.event.kind == FocusEventKind::Target {
            // The target is the header, or something in the content.  Whichever takes the
            // focus takes it from the other.
            let mut changed = false;
            let had_header = self.control.is_focused();
            event.focus = had_header;
            self.control.handle_focus(&self.base, focusable, event);
            if event.focus && !had_header {
                changed |= self.children.blur(&mut event.inputs);
            } else {
                event.focus = false;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
                if event.focus && had_header {
                    let mut blur = WidgetEvent::new(FocusEvent::new(
                        FocusEventKind::Blur,
                        event.event.center,
                        None,
                    ));
                    blur.focus = true;
                    self.control.handle_focus(&self.base, focusable, &mut blur);
                    event.inputs.append(&mut blur.inputs);
                }
            }
            event.focus = self.control.is_focused() || self.children.has_focus();
            return self.after_routing(changed);
        }
        // The header comes first in tab order, then the content.
        let forward = matches!(event.event.kind, Forward | Down | Right);
        let header = |event: &mut WidgetEvent<FocusEvent>| {
            event.focus = self.control.is_focused();
            self.control.handle_focus(&self.base, focusable, event);
            event.focus
        };
        if event.event.kind == Blur {
            if self.control.is_focused() {
                header(event);
            }
            if self.children.has_focus() {
                event.focus = true;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
            }
            event.focus = false;
            return self.after_routing(changed);
        }
        let had_header = self.control.is_focused();
        let had_children = self.children.has_focus();
        let mut done = false;
        if had_header {
            // The header gives the focus up; it moves on to the content or out.
            header(event);
            if forward {
                event.focus = false;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
                done = event.focus;
            }
        } else if had_children {
            event.focus = true;
            changed |= self
                .children
                .route_focus(&children, Some(Direction::Vertical), event);
            done = event.focus;
            if !done && !forward {
                done = header(event);
            }
        } else if forward {
            done = header(event);
            if !done {
                event.focus = false;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
                done = event.focus;
            }
        } else {
            event.focus = false;
            changed |= self
                .children
                .route_focus(&children, Some(Direction::Vertical), event);
            done = event.focus;
            if !done {
                done = header(event);
            }
        }
        event.focus = done;
        self.after_routing(changed)
    }
}

/// Register the expander style: `section`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    let theme = theme.clone();
    host.register(
        IFACE_EXPANDER,
        "section",
        move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
            Expander::new(id, iface, style, errors, theme.clone()) as Arc<dyn ElementWidget>
        },
    );
}
