//! Messages: [Bulma's message](https://bulma.io/documentation/components/message/)s.
//!
//! Generated from the widget mapping `message.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, after `message-`, separated from the others by `-`.
pub const MESSAGE_COLORS: [&str; 10] = [
    "white", "light", "dark", "black", "text", "primary", "info", "success", "warning", "danger",
];

/// The `container` style `message`.
pub const CONTAINER_STYLE_MESSAGE: &str = "message";

/// The `container` style `message-white`.
pub const CONTAINER_STYLE_MESSAGE_WHITE: &str = "message-white";

/// The `container` style `message-light`.
pub const CONTAINER_STYLE_MESSAGE_LIGHT: &str = "message-light";

/// The `container` style `message-dark`.
pub const CONTAINER_STYLE_MESSAGE_DARK: &str = "message-dark";

/// The `container` style `message-black`.
pub const CONTAINER_STYLE_MESSAGE_BLACK: &str = "message-black";

/// The `container` style `message-text`.
pub const CONTAINER_STYLE_MESSAGE_TEXT: &str = "message-text";

/// The `container` style `message-primary`.
pub const CONTAINER_STYLE_MESSAGE_PRIMARY: &str = "message-primary";

/// The `container` style `message-info`.
pub const CONTAINER_STYLE_MESSAGE_INFO: &str = "message-info";

/// The `container` style `message-success`.
pub const CONTAINER_STYLE_MESSAGE_SUCCESS: &str = "message-success";

/// The `container` style `message-warning`.
pub const CONTAINER_STYLE_MESSAGE_WARNING: &str = "message-warning";

/// The `container` style `message-danger`.
pub const CONTAINER_STYLE_MESSAGE_DANGER: &str = "message-danger";

/// Every style that the widget is registered for.
pub const MESSAGE_STYLES: [&str; 11] = [
    CONTAINER_STYLE_MESSAGE,
    CONTAINER_STYLE_MESSAGE_WHITE,
    CONTAINER_STYLE_MESSAGE_LIGHT,
    CONTAINER_STYLE_MESSAGE_DARK,
    CONTAINER_STYLE_MESSAGE_BLACK,
    CONTAINER_STYLE_MESSAGE_TEXT,
    CONTAINER_STYLE_MESSAGE_PRIMARY,
    CONTAINER_STYLE_MESSAGE_INFO,
    CONTAINER_STYLE_MESSAGE_SUCCESS,
    CONTAINER_STYLE_MESSAGE_WARNING,
    CONTAINER_STYLE_MESSAGE_DANGER,
];

/// The property for a message's size: `small`, `normal` (the default), `medium`, or
/// `large`.
pub const MESSAGE_PROP_SIZE: &str = "size";

/// Slot: the message's body.
pub const MESSAGE_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the message's header, a title.
pub const MESSAGE_SLOT_HEADER: &str = "header";

/// Slot: a delete button, at the end of the header.
pub const MESSAGE_SLOT_DELETE: &str = "delete";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const MESSAGE_SLOTS: [&str; 2] = [MESSAGE_SLOT_HEADER, MESSAGE_SLOT_DELETE];

/// Renders a container as Bulma's `message`: a colored block of text, with its
/// [header](MESSAGE_SLOT_HEADER) above it, and a
/// [delete](crate::design_system::render_delete) button, in its
/// [`delete`](MESSAGE_SLOT_DELETE) slot, at the header's end.  The header isn't shown
/// when both of its slots are empty.  The style is `message`, in Bulma's default color, or `message` and a color, separated
/// by a hyphen, as in `message-primary` ([`CONTAINER_STYLE_MESSAGE_PRIMARY`]): see
/// [`MESSAGE_STYLES`].
///
/// The [`MESSAGE_PROP_SIZE`] property is Bulma's class for it, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<article>`'s.
pub fn render_message(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let colors = match style {
        "message-white" => "is-white",
        "message-light" => "is-light",
        "message-dark" => "is-dark",
        "message-black" => "is-black",
        "message-text" => "is-text",
        "message-primary" => "is-primary",
        "message-info" => "is-info",
        "message-success" => "is-success",
        "message-warning" => "is-warning",
        "message-danger" => "is-danger",
        _ => "",
    };
    rsx! {
        article {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("message"), retrace_core::PropValue::from(colors), match retrace_dioxus::text_of(&element.prop(MESSAGE_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(MESSAGE_SLOT_HEADER).is_empty() || !element.slot(MESSAGE_SLOT_DELETE).is_empty() {
                div {
                    "class": "message-header",
                    p {
                        {element.slot(MESSAGE_SLOT_HEADER).render()}
                    }
                    {element.slot(MESSAGE_SLOT_DELETE).render()}
                }
            }
            div {
                "class": "message-body",
                {element.slot(MESSAGE_SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`MESSAGE_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/message.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/message.scss");
    for style in MESSAGE_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_message),
        );
    }
}
