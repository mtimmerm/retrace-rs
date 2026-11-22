//! The default windows: a bordered panel sized to its content, and layers and popups
//! that fill the space they are given.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::{Direction, Position, Rect};
use ratatui::text::Span;
use ratatui::widgets::{Block, Clear, Widget};
use retrace::{
    ElementId, ErrorReporter, IFACE_WINDOW, INPUT_CLICK, INPUT_REMOVE, MSG_FOCUS, MSG_KEY,
    PROP_TITLE, PropValue, SLOT_MAIN,
};

use super::spacing::{inner_width, outer_height, outer_width};
use super::text::width_of;
use super::theme::Theme;
use crate::constraints::{SizeConstraint, covering, item_height, item_width, sum};
use crate::container::Children;
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    CHANGE_FOCUS, ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate,
    FocusEvent, FocusEventKind, SlotItem, TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The look of a [`Window`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowVariant {
    /// Embedded in its layout: a border, with the title in its top edge, sized to the
    /// content.
    Panel,
    /// Fills the space it is given, and hides whatever is behind it.  No border, and the
    /// title isn't shown.
    Layer,
    /// A terminal can't float a window, so a popup is a layer with a border, and the
    /// title in its top edge.  When the application listens for requests to close it
    /// ([`INPUT_REMOVE`]), it has a close button, `[×]`, at the right of its top edge.
    Popup,
}

impl WindowVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "panel" => Self::Panel,
            "layer" => Self::Layer,
            "popup" => Self::Popup,
            _ => return None,
        })
    }

    /// Whether the variant has a border.
    fn bordered(self) -> bool {
        self != Self::Layer
    }

    /// Whether the variant fills the space it is given, hiding what's behind it.
    fn fills(self) -> bool {
        self != Self::Panel
    }
}

/// A window: the children in its main slot laid out as a column, like a
/// [`ColElement`](crate::standard_containers::ColElement), with or without a border
/// (see [`WindowVariant`]).
///
/// Input that its contents don't consume is the window's: a left mouse press is a
/// click ([`INPUT_CLICK`]), and a key press is a [`MSG_KEY`] message whose value names
/// the key (see [`key_name`]), each sent when the application listens for it.  The keys
/// that move the focus, Tab, Shift+Tab, and the arrow keys without modifiers, are left
/// to do that.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct Window {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: WindowVariant,
    children: Children,
    constraints: Mutex<ItemConstraints>,
    /// Where the close button was last drawn, if it was.
    close_button: Mutex<Option<Rect>>,
}

impl Window {
    /// Create the window for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: WindowVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            children: Children::new(),
            constraints: Mutex::default(),
            close_button: Mutex::new(None),
        })
    }

    /// Where the close button goes when the window is rendered into `area`, without its
    /// margins: at the right of the top edge, if the window has one, the application
    /// listens for requests to close it, and there is room.
    fn close_button_area(&self, area: Rect) -> Option<Rect> {
        (self.variant == WindowVariant::Popup
            && self.base.listens_for(INPUT_REMOVE)
            && area.width >= 8)
            .then(|| Rect::new(area.right() - 5, area.y, 3, 1))
    }

    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// The window's title, if it shows one.
    fn title(&self) -> Option<String> {
        if !self.variant.bordered() {
            return None;
        }
        let title = self.base.prop(PROP_TITLE);
        title.as_str().filter(|t| !t.is_empty()).map(str::to_owned)
    }

    /// The width and height the border takes.
    fn border(&self) -> u16 {
        if self.variant.bordered() { 2 } else { 0 }
    }

    fn layout_options(&self) -> LinearLayoutOptions {
        LinearLayoutOptions {
            direction: Direction::Vertical,
            gap: self.base.get_gap_prop().unwrap_or(0),
            justify: self.base.get_justify_prop().unwrap_or_default(),
            align: self.base.get_align_prop().unwrap_or_default(),
        }
    }

    /// The constraint as the variant wants it: a filling window grows without limit.
    fn sized(&self, content: SizeConstraint) -> SizeConstraint {
        if self.variant.fills() {
            SizeConstraint::new(content.min, u16::MAX, content.grow.max(1.0))
        } else {
            content
        }
    }

    /// The area the children are laid out in when the window is rendered into `area`.
    fn content_area(&self, area: Rect) -> Rect {
        let area = self.base.margins().inset(area);
        let area = if self.variant.bordered() {
            Block::bordered().inner(area)
        } else {
            area
        };
        self.base.padding().inset(area)
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }
}

impl ElementWidgetImpl for Window {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    /// A [`MSG_FOCUS`] message takes the focus into the window: a control in it that
    /// has the focus keeps it, and otherwise the first one in tab order that takes it
    /// gets it, as if by Tab.  If something in the window ends up with the focus, that
    /// is a [`CHANGE_FOCUS`] for the window's parent.  These focus changes aren't
    /// reported to the application.
    fn handle_control_message(&self, name: &str, value: &PropValue<'_>) -> Option<&'static str> {
        let _ = value;
        if name != MSG_FOCUS {
            return None;
        }
        if !self.children.has_focus() {
            let forward = FocusEvent::new(FocusEventKind::Forward, Position::default());
            let changed = self.children.route_focus(
                &child_elements(&self.items()),
                Some(Direction::Vertical),
                &mut WidgetEvent::new(forward),
            );
            self.after_routing(changed);
        }
        self.children.has_focus().then_some(CHANGE_FOCUS)
    }

    /// A child that takes the focus becomes the focused child.
    fn child_layout_changed(
        &self,
        child: &Arc<dyn ElementWidget>,
        change: &'static str,
    ) -> Option<&'static str> {
        if change == CHANGE_FOCUS {
            self.children.focus_taken(child);
        }
        self.base.child_changed(change)
    }

    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        // The title is in the border, which it can widen.
        let changed = self.base.set_prop(name, value);
        if name == PROP_TITLE && self.variant.bordered() {
            self.base.invalidate_constraints() || changed
        } else {
            changed
        }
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
            let title_width = self.title().map_or(0, |title| width_of(&title) + 2);
            let content = covering(&[covering(&widths), SizeConstraint::fixed(title_width)]);
            self.constraints.lock().widths = widths;
            let border = self.border();
            outer_width(
                &self.base,
                self.sized(content).with_margin(border / 2, border / 2),
            )
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let border = self.border();
            let inner = inner_width(&self.base, width).saturating_sub(border);
            let options = self.layout_options();
            let mut constraints = self.constraints.lock();
            let widths = options.extents_across(inner, &constraints.widths);
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let gaps = options.gaps_between(heights.len());
            let content = sum(&heights).with_margin(0, gaps);
            constraints.heights = heights;
            outer_height(
                &self.base,
                self.sized(content).with_margin(border / 2, border / 2),
            )
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = self.base.margins().inset(area);
        if area.is_empty() {
            return;
        }
        if self.variant.fills() {
            Clear.render(area, buf);
        }
        if self.variant.bordered() {
            let mut block = Block::bordered()
                .border_set(self.theme.symbols.panel_border)
                .border_style(self.theme.border);
            if let Some(title) = self.title() {
                block = block.title(Span::styled(format!(" {title} "), self.theme.heading));
            }
            block.render(area, buf);
        }
        let close_button = self.close_button_area(area);
        if let Some(button) = close_button {
            buf.set_string(button.x, button.y, "[×]", self.theme.border);
        }
        *self.close_button.lock() = close_button;
        let content = self.content_area(area);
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
        self.children
            .focus_center(self.content_area(area))
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.children.focus_cursor(self.content_area(area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = self.children.route_key(event);
        if !event.consumed
            && self.base.listens_for(MSG_KEY)
            && let Some(name) = key_name(&event.event)
        {
            let message = WidgetInput::Message(MSG_KEY, PropValue::String(name));
            event.send(self.base.id(), message, true);
        }
        self.after_routing(changed)
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let pressed = event.event.kind == MouseEventKind::Down(MouseButton::Left);
        let point = Position::new(event.event.column, event.event.row);
        if pressed
            && self
                .close_button
                .lock()
                .is_some_and(|button| button.contains(point))
        {
            event.send(self.base.id(), WidgetInput::Event(INPUT_REMOVE), true);
            return false;
        }
        let changed = self.children.route_mouse(event);
        if !event.consumed
            && event.event.kind == MouseEventKind::Down(MouseButton::Left)
            && self.base.listens_for(INPUT_CLICK)
        {
            event.send(self.base.id(), WidgetInput::Event(INPUT_CLICK), true);
        }
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let changed = self.children.route_focus(
            &child_elements(&self.items()),
            Some(Direction::Vertical),
            event,
        );
        self.after_routing(changed)
    }
}

/// The name of a key press, as a window reports it in a [`MSG_KEY`] message: the W3C
/// key attribute value of the key, after those of the modifiers held, in the order of
/// the `KeyboardEvent` properties (`Control`, `Shift`, `Alt`, `Meta`), joined by `+`.
/// For example, `Control+Shift+K`, `Enter`, or `ArrowLeft`.
///
/// None for the keys that move the focus, Tab, Shift+Tab, and the arrow keys without
/// modifiers, and for keys that have no W3C name or that are modifiers themselves.
pub fn key_name(key: &KeyEvent) -> Option<String> {
    let arrow = matches!(
        key.code,
        KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right
    );
    if arrow && key.modifiers.is_empty() {
        // TODO not really appropriate
        return None;
    }
    let key_value = match key.code {
        KeyCode::Char(' ') => " ".to_owned(),
        KeyCode::Char(c) => c.to_string(),
        KeyCode::Enter => "Enter".to_owned(),
        KeyCode::Esc => "Escape".to_owned(),
        KeyCode::Backspace => "Backspace".to_owned(),
        KeyCode::Delete => "Delete".to_owned(),
        KeyCode::Insert => "Insert".to_owned(),
        KeyCode::Home => "Home".to_owned(),
        KeyCode::End => "End".to_owned(),
        KeyCode::PageUp => "PageUp".to_owned(),
        KeyCode::PageDown => "PageDown".to_owned(),
        KeyCode::Up => "ArrowUp".to_owned(),
        KeyCode::Down => "ArrowDown".to_owned(),
        KeyCode::Left => "ArrowLeft".to_owned(),
        KeyCode::Right => "ArrowRight".to_owned(),
        KeyCode::F(n) => format!("F{n}"),
        KeyCode::CapsLock => "CapsLock".to_owned(),
        KeyCode::ScrollLock => "ScrollLock".to_owned(),
        KeyCode::NumLock => "NumLock".to_owned(),
        KeyCode::PrintScreen => "PrintScreen".to_owned(),
        KeyCode::Pause => "Pause".to_owned(),
        KeyCode::Menu => "ContextMenu".to_owned(),
        _ => return None,
    };
    let mut name = String::new();
    let modifiers = key.modifiers;
    for (flags, modifier) in [
        (KeyModifiers::CONTROL, "Control+"),
        (KeyModifiers::SHIFT, "Shift+"),
        (KeyModifiers::ALT, "Alt+"),
        (KeyModifiers::SUPER | KeyModifiers::META, "Meta+"),
    ] {
        if modifiers.intersects(flags) {
            name.push_str(modifier);
        }
    }
    name.push_str(&key_value);
    Some(name)
}

/// Register the window styles: `panel`, `layer`, and `popup`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("panel", WindowVariant::Panel),
        ("layer", WindowVariant::Layer),
        ("popup", WindowVariant::Popup),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_WINDOW,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                Window::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
