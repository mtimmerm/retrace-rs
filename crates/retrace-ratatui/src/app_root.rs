//! The root of an app's element tree: the windows, stacked on the terminal.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use retrace::{
    ErrorReporter, INPUT_CLICK, MSG_FOCUS, MSG_KEY, PROP_TITLE, PropValue, SLOT_MAIN,
    TARGET_ID_ROOT,
};

use crate::constraints::{Justify, SizeConstraint, item_height, item_width};
use crate::container::Children;
use crate::default_widgets::key_name;
use crate::standard_containers::{ItemConstraints, render_item};
use crate::widget::{
    CHANGE_FOCUS, ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate,
    FocusEvent, FocusEventKind, SlotItem, TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The root element of an app ([`TARGET_ID_ROOT`]), which the presenter provides: the
/// items of its main slot are the app's windows, which a terminal can only show one
/// above another.
///
/// Every window is laid out over the whole terminal, like the children of a
/// [`StackElement`](crate::standard_containers::StackElement): in each direction it
/// grows as far as its growth factor and maximum let it, and when that doesn't fill the
/// terminal, it is placed as the root's `justify` (horizontal) and `align` (vertical)
/// properties say, centered unless they say otherwise.  The windows are drawn in order,
/// so the last is on top, and only the top window receives input: keys, the mouse,
/// and the focus.  It receives key presses even when nothing in it has the focus.  A
/// window under it loses the focus when another is put on top.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct AppRoot {
    base: ElementWidgetBase,
    /// The windows' constraints, determined during layout.
    constraints: Mutex<ItemConstraints>,
    /// Input routing, which only ever knows the top window.
    top: Children,
}

impl AppRoot {
    /// Create the root, reporting errors to `error_reporter`.
    pub fn new(error_reporter: Arc<dyn ErrorReporter>) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(TARGET_ID_ROOT, "", "", error_reporter),
            constraints: Mutex::default(),
            top: Children::new(),
        })
    }

    /// Whether the focus is in the app: in its top window.
    pub(crate) fn has_focus(&self) -> bool {
        self.top.has_focus()
    }

    /// The app's title: the root's [`title`](PROP_TITLE) property, if it is set.
    pub(crate) fn title(&self) -> Option<String> {
        let title = self.base.prop(PROP_TITLE);
        title.as_str().filter(|t| !t.is_empty()).map(str::to_owned)
    }

    /// The windows, bottom first.
    fn windows(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// The top window, if it is an element (a run of text takes no input).
    fn top_window(&self) -> Option<Arc<dyn ElementWidget>> {
        match self.windows().last() {
            Some(SlotItem::Element(window)) => Some(window.clone()),
            _ => None,
        }
    }

    /// The top window, as the only child input can be routed to.
    fn routable(&self) -> Vec<Arc<dyn ElementWidget>> {
        self.top_window().into_iter().collect()
    }

    /// How a window that doesn't fill the terminal is placed, horizontally and
    /// vertically: centered unless the `justify` and `align` properties say otherwise.
    fn placement(&self) -> (Justify, Justify) {
        (
            self.base.get_justify_prop().unwrap_or(Justify::Center),
            self.base.get_align_prop().unwrap_or(Justify::Center),
        )
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }
}

impl ElementWidgetImpl for AppRoot {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    /// A [`MSG_FOCUS`] message takes the focus into the top window: a control in it that
    /// has the focus keeps it, and otherwise the first one in tab order that takes it
    /// gets it, as if by Tab.  If something in the window ends up with the focus, that
    /// is a [`CHANGE_FOCUS`] for the window's parent.  These focus changes aren't
    /// reported to the application.
    fn handle_control_message(&self, name: &str, value: &PropValue<'_>) -> Option<&'static str> {
        let _ = value;
        if name != MSG_FOCUS {
            return None;
        }
        if !self.top.has_focus() {
            let forward = FocusEvent::new(FocusEventKind::Forward, Position::default());
            let changed =
                self.top
                    .route_focus(&self.routable(), None, &mut WidgetEvent::new(forward));
            self.after_routing(changed);
        }
        self.top.has_focus().then_some(CHANGE_FOCUS)
    }

    /// Only the top window can take the focus, which makes it the focused window.
    fn child_layout_changed(
        &self,
        child: &Arc<dyn ElementWidget>,
        change: &'static str,
    ) -> Option<&'static str> {
        if change == CHANGE_FOCUS {
            // TODO trigger a refresh, and when it arrives, send an event that dispatches INPUT_FOCUS and INPUT_BLUR
            if !self.routable().iter().any(|top| Arc::ptr_eq(top, child)) {
                return None;
            }
            self.top.focus_taken(child);
        }
        self.base.child_changed(change)
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        // Forget the focus unless it is still in the top window.
        self.top.retain(&self.routable());
        changed
    }

    /// The root takes the whole terminal, whatever its windows need.
    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let widths: Vec<SizeConstraint> = self
                .windows()
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            self.constraints.lock().widths = widths;
            SizeConstraint::fill(1.0)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            // Each window's height is asked at the width it will be drawn at.
            let (justify, _) = self.placement();
            let mut constraints = self.constraints.lock();
            let heights: Vec<SizeConstraint> = self
                .windows()
                .iter()
                .zip(&constraints.widths)
                .map(|(item, w)| item_height(item, justify.place(width, w).1))
                .collect();
            constraints.heights = heights;
            SizeConstraint::fill(1.0)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let windows = self.windows();
        let (justify, align) = self.placement();
        let constraints = self.constraints.lock().clone();
        let mut top = None;
        for ((window, w), h) in windows
            .iter()
            .zip(&constraints.widths)
            .zip(&constraints.heights)
        {
            let (x, width) = justify.place(area.width, w);
            let (y, height) = align.place(area.height, h);
            let window_area = Rect::new(area.x + x, area.y + y, width, height);
            // A window covers whatever is under it.
            buf.set_style(window_area, ratatui::style::Style::reset());
            for position in window_area.positions() {
                if let Some(cell) = buf.cell_mut(position) {
                    cell.set_symbol(" ");
                }
            }
            render_item(window, window_area, buf);
            top = match window {
                SlotItem::Element(element) => Some((element.clone(), window_area)),
                SlotItem::Text(_) => None,
            };
        }
        self.top.rendered(area, top.into_iter().collect());
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.top
            .focus_center(area)
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.top.focus_cursor(area)
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = if self.top.has_focus() {
            self.top.route_key(event)
        } else if let Some(window) = self.top_window() {
            // Nothing has the focus: the top window gets the key anyway, without it, so
            // that a window can take keys that nothing focused consumes.
            event.focus = false;
            let changed = window.handle_key(event);
            event.focus = self.top.has_focus();
            changed
        } else {
            false
        };
        // What the windows don't consume is the root's.
        if !event.consumed
            && self.base.listens_for(MSG_KEY)
            && let Some(name) = key_name(&event.event)
        {
            let message = WidgetInput::Message(MSG_KEY, PropValue::String(name));
            event.send(TARGET_ID_ROOT, message, true);
        }
        self.after_routing(changed)
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        // Only the top window was recorded as rendered, so a press outside it goes
        // nowhere but to the root.
        let changed = self.top.route_mouse(event);
        if !event.consumed
            && event.event.kind == MouseEventKind::Down(MouseButton::Left)
            && self.base.listens_for(INPUT_CLICK)
        {
            event.send(TARGET_ID_ROOT, WidgetInput::Event(INPUT_CLICK), true);
        }
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let changed = self.top.route_focus(&self.routable(), None, event);
        self.after_routing(changed)
    }
}
