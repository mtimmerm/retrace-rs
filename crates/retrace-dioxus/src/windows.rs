//! The standard windows: panels, layers, and popups.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace_core::{INPUT_CLICK, MSG_KEY, PROP_TITLE, PropValue, SLOT_MAIN};

use crate::element::ElementRef;
use crate::focus::take_focus_on_request;

/// The class of every window's HTML element, by which a window that is asked to take
/// the focus is told from a control: see [`take_focus_on_request`].
pub(crate) const WINDOW_CLASS: &str = "retrace-window";

/// The window's title, or an empty string.
pub(crate) fn title(element: &ElementRef) -> String {
    element
        .prop(PROP_TITLE)
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// Report a click that the window's contents let through, if the application listens
/// for it.
pub(crate) fn clicked(element: &ElementRef, event: MouseEvent) {
    if element.listens_for(INPUT_CLICK) {
        event.stop_propagation();
        element.send_event(INPUT_CLICK);
    }
}

/// Report a key press that the window's contents let through as a [`MSG_KEY`]
/// message, if the application listens for it.
pub(crate) fn key_pressed(element: &ElementRef, event: KeyboardEvent) {
    if element.listens_for(MSG_KEY)
        && let Some(name) = key_name(&event.key(), event.modifiers())
    {
        event.prevent_default();
        event.stop_propagation();
        element.send_message(MSG_KEY, &PropValue::String(name));
    }
}

/// The name of a key press, as a window reports it in a [`MSG_KEY`] message: the W3C
/// key attribute value of the key, after those of the modifiers held, in the order of
/// the `KeyboardEvent` properties (`Control`, `Shift`, `Alt`, `Meta`), joined by `+`.
/// For example, `Control+Shift+K`, `Enter`, or `ArrowLeft`.
///
/// None for Tab, which moves the focus, and for modifier keys themselves.
pub fn key_name(key: &Key, modifiers: Modifiers) -> Option<String> {
    use Key::*;
    if matches!(
        key,
        Tab | Unidentified
            | Alt
            | AltGraph
            | Control
            | Shift
            | Meta
            | Super
            | Hyper
            | Fn
            | FnLock
            | Symbol
            | SymbolLock
    ) {
        return None;
    }
    let mut name = String::new();
    for (held, modifier) in [
        (modifiers.ctrl(), "Control+"),
        (modifiers.shift(), "Shift+"),
        (modifiers.alt(), "Alt+"),
        (modifiers.meta(), "Meta+"),
    ] {
        if held {
            name.push_str(modifier);
        }
    }
    name.push_str(&key.to_string());
    Some(name)
}

/// Renders a panel: a window embedded in its layout, sized to its content, with its
/// title above the content.
///
/// Clicks and key presses that the content lets through are the window's: a click is
/// reported as [`INPUT_CLICK`] and a key press as a [`MSG_KEY`] message (see
/// [`key_name`]), when the application listens for them.  A control that handles a
/// click or a key itself stops it from propagating.  When the application asks the
/// window to take the focus, it is [taken](take_focus_on_request) into the window.
pub fn render_panel(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    take_focus_on_request(&element);
    let title = title(&element);
    let (clicks, keys) = (element.clone(), element.clone());
    rsx! {
        div {
            class: element.classes("retrace-window retrace-panel"),
            "data-retrace-id": "{element.id()}",
            style: "display: inline-flex; flex-direction: column; border: 1px solid; border-radius: 4px;",
            title: "{title}",
            tabindex: "0",
            onclick: move |event| clicked(&clicks, event),
            onkeydown: move |event| key_pressed(&keys, event),
            if !title.is_empty() {
                div { class: "retrace-window-title", style: "padding: 0 0.5em; font-weight: bold;",
                    "{title}"
                }
            }
            {element.slot(SLOT_MAIN).render()}
        }
    }
}

/// Renders a layer: a window that takes all the space it's offered.  It has no
/// background of its own: to hide whatever is behind it, the app's CSS gives the class
/// `retrace-layer` one.  Its title isn't shown, but is its tooltip.  Input and the focus
/// are handled like a [panel's](render_panel).
pub fn render_layer(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    take_focus_on_request(&element);
    layer(&element)
}

/// A layer's content: `element`'s main slot, filling the space it's offered.
pub(crate) fn layer(element: &ElementRef) -> Element {
    let title = title(element);
    let (clicks, keys) = (element.clone(), element.clone());
    rsx! {
        div {
            class: element.classes("retrace-window retrace-layer"),
            "data-retrace-id": "{element.id()}",
            style: "display: flex; flex-direction: column; flex: 1 1 auto; align-self: stretch; \
                width: 100%; height: 100%; box-sizing: border-box;",
            title: "{title}",
            tabindex: "0",
            onclick: move |event| clicked(&clicks, event),
            onkeydown: move |event| key_pressed(&keys, event),
            {element.slot(SLOT_MAIN).render()}
        }
    }
}

/// The property for the initial size of a popup's content area, as
/// [`Coords`](PropValue::Coords): its width and height, in pixels.  On the desktop, the
/// root's, as it is first rendered, is the initial size of the main window's content
/// area, when the host [runs](retrace_core::ElementUiHost::run) the app.
pub const PROP_SIZE: &str = "size";

/// Renders a popup.
///
/// On the desktop platform, with this crate's `desktop` feature, a popup is a window of
/// its own, opened when the element is first rendered and closed when it is removed.
/// Its title is the [`title`](PROP_TITLE) property, and its content area is initially
/// the [`size`](PROP_SIZE) property's size, if that is coordinates.  The popup's
/// content is a [layer](render_layer) filling the window.  When the user tries to close
/// the window, it stays open, and the popup reports
/// [`INPUT_REMOVE`](retrace_core::INPUT_REMOVE) if the application listens for it, so that
/// the application decides what to do.
///
/// Elsewhere, a popup is rendered exactly like a layer.
pub fn render_popup(iface: &str, style: &str, element: ReadSignal<ElementRef>) -> Element {
    #[cfg(feature = "desktop")]
    if try_consume_context::<dioxus::desktop::DesktopContext>().is_some() {
        return crate::desktop::render_popup_window(element);
    }
    render_layer(iface, style, element)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_named_with_their_modifiers_in_order() {
        let all = Modifiers::CONTROL | Modifiers::SHIFT | Modifiers::ALT | Modifiers::META;
        assert_eq!(
            key_name(&Key::Character("k".into()), all).as_deref(),
            Some("Control+Shift+Alt+Meta+k")
        );
        assert_eq!(
            key_name(&Key::Enter, Modifiers::empty()).as_deref(),
            Some("Enter")
        );
        assert_eq!(
            key_name(&Key::ArrowLeft, Modifiers::SHIFT).as_deref(),
            Some("Shift+ArrowLeft")
        );
        // Modifiers alone, and Tab, which moves the focus, aren't reported.
        assert_eq!(key_name(&Key::Control, Modifiers::CONTROL), None);
        assert_eq!(key_name(&Key::Tab, Modifiers::empty()), None);
    }
}
