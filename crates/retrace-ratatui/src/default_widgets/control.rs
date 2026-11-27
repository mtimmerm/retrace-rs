//! What the interactive default widgets share: the keyboard focus of a leaf control,
//! and the conventions for enabling and activating one.

use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use retrace_core::{INPUT_BLUR, INPUT_FOCUS, PROP_ENABLED};

use crate::widget::{ElementWidgetBase, FocusEvent, FocusEventKind, WidgetEvent, WidgetInput};

/// The focus state of a leaf control, with the leaf's side of the focus protocol (see
/// the [crate docs](crate#input-routing)): it takes the focus when a focus
/// change or a mouse press reaches it and it is focusable, gives it up on a blur, and
/// reports both to the application when they are listened for.  It also takes the focus
/// when a [`Target`](FocusEventKind::Target) change names it, which is how it takes it
/// when the application asks.
#[derive(Default)]
pub struct Control {
    focused: AtomicBool,
}

impl Control {
    /// A control without the focus.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the control has the focus.
    pub fn is_focused(&self) -> bool {
        self.focused.load(Ordering::Relaxed)
    }

    /// Handle a focus change as a leaf: a blur clears the focus, a
    /// [`Target`](FocusEventKind::Target) change takes it if it names the control and the
    /// control is `focusable` (and otherwise leaves it as it is), and any other change
    /// toggles it if the control is `focusable`.  The change is reported through
    /// `event` if the application listens for it.
    pub fn handle_focus(
        &self,
        base: &ElementWidgetBase,
        focusable: bool,
        event: &mut WidgetEvent<FocusEvent>,
    ) {
        if event.event.kind == FocusEventKind::Target {
            if let Some(id) = event.event.target
                && focusable
                && id == base.id()
            {
                event.focus = true;
            } else {
                // we don't blur on a missed target search
                return;
            }
        } else if event.event.kind == FocusEventKind::Blur {
            event.focus = false;
        } else if focusable {
            event.focus = !event.focus;
        }
        self.focus_changed(base, event);
    }

    /// Handle a mouse event as a leaf: a left press takes the focus if the control is
    /// `focusable`, consuming the event, and is reported if listened for.  Returns
    /// whether the event was a left press, for the control to act on.
    pub fn handle_press(
        &self,
        base: &ElementWidgetBase,
        focusable: bool,
        event: &mut WidgetEvent<MouseEvent>,
    ) -> bool {
        if event.event.kind != MouseEventKind::Down(MouseButton::Left) {
            return false;
        }
        if focusable {
            event.focus = true;
            event.consume();
        }
        self.focus_changed(base, event);
        true
    }

    /// Record the focus state `event` ends up with, reporting the change to the
    /// application if it listens for it.
    pub fn focus_changed<E>(&self, base: &ElementWidgetBase, event: &mut WidgetEvent<E>) {
        let before = self.focused.swap(event.focus, Ordering::Relaxed);
        if before == event.focus {
            return;
        }
        let name = if event.focus { INPUT_FOCUS } else { INPUT_BLUR };
        if base.listens_for(name) {
            event.send(base.id(), WidgetInput::Event(name), false);
        }
    }
}

/// Whether the element is enabled: its [`enabled`](PROP_ENABLED) property, or true.
pub fn is_enabled(base: &ElementWidgetBase) -> bool {
    base.prop(PROP_ENABLED).as_bool().unwrap_or(true)
}

/// Whether the element can take the focus: it is enabled, and the application listens
/// for something from it.
pub fn is_focusable(base: &ElementWidgetBase) -> bool {
    is_enabled(base) && base.has_listeners()
}

/// Whether a key press activates a control: Enter or Space.
pub fn activates(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Enter | KeyCode::Char(' '))
}
