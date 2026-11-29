//! Delete buttons: [Bulma's delete](https://bulma.io/documentation/elements/delete/) buttons.
//!
//! Generated from the widget mapping `delete.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button` style `delete`.
pub const BUTTON_STYLE_DELETE: &str = "delete";

/// Every style that the widget is registered for.
pub const DELETE_STYLES: [&str; 1] = [BUTTON_STYLE_DELETE];

/// The property for a delete button's size: `small`, `normal` (the default),
/// `medium`, or `large`.
pub const DELETE_PROP_SIZE: &str = "size";

/// Renders a button as Bulma's `delete`: a native `<button>` that is a small round
/// button with a cross, for removing or closing something, like a notification: the
/// `delete` style ([`BUTTON_STYLE_DELETE`]).
///
/// It shows no label: the text of the element's label slot is the button's
/// `aria-label`, which assistive technologies read as what it does (elements in the
/// slot are left out), and its icon, badge, and description slots aren't shown.  The
/// [`DELETE_PROP_SIZE`] property is Bulma's class for it, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<button>`'s.
///
/// The button is disabled when its element isn't enabled, or when the application
/// doesn't listen for its clicks.  It reports clicks, and the focus coming and going,
/// when the application listens for them, and takes the focus when the application asks
/// it to.
pub fn render_delete(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true)
        && element.listens_for(retrace_core::INPUT_CLICK);
    let on_click_when = enabled;
    let on_click = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        button {
            "data-retrace-id": "{element.id()}",
            "type": "button",
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("delete"), match retrace_dioxus::text_of(&element.prop(DELETE_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "aria-label": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_LABEL)),
            "disabled": !enabled,
            onclick: move |event: MouseEvent| {
                if on_click_when && on_click.listens_for(retrace_core::INPUT_CLICK) {
                    event.stop_propagation();
                    on_click.send_event(retrace_core::INPUT_CLICK);
                }
            },
            onfocus: move |_: FocusEvent| {
                if on_focus.listens_for(retrace_core::INPUT_FOCUS) {
                    on_focus.send_event(retrace_core::INPUT_FOCUS);
                }
            },
            onblur: move |_: FocusEvent| {
                if on_blur.listens_for(retrace_core::INPUT_BLUR) {
                    on_blur.send_event(retrace_core::INPUT_BLUR);
                }
            },
        }
    }
}

/// Register the widget for each style in [`DELETE_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/delete.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/delete.scss");
    for style in DELETE_STYLES {
        registration.register(retrace_core::IFACE_BUTTON, style, Arc::new(render_delete));
    }
}
