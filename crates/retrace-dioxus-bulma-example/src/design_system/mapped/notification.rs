//! Notifications: [Bulma's notification](https://bulma.io/documentation/elements/notification/)s.
//!
//! Generated from the widget mapping `notification.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, after `notification-`, separated from the others by `-`.
pub const NOTIFICATION_COLORS: [&str; 10] = [
    "white", "light", "dark", "black", "text", "primary", "info", "success", "warning", "danger",
];

/// The `container` style `notification`.
pub const CONTAINER_STYLE_NOTIFICATION: &str = "notification";

/// The `container` style `notification-white`.
pub const CONTAINER_STYLE_NOTIFICATION_WHITE: &str = "notification-white";

/// The `container` style `notification-light`.
pub const CONTAINER_STYLE_NOTIFICATION_LIGHT: &str = "notification-light";

/// The `container` style `notification-dark`.
pub const CONTAINER_STYLE_NOTIFICATION_DARK: &str = "notification-dark";

/// The `container` style `notification-black`.
pub const CONTAINER_STYLE_NOTIFICATION_BLACK: &str = "notification-black";

/// The `container` style `notification-text`.
pub const CONTAINER_STYLE_NOTIFICATION_TEXT: &str = "notification-text";

/// The `container` style `notification-primary`.
pub const CONTAINER_STYLE_NOTIFICATION_PRIMARY: &str = "notification-primary";

/// The `container` style `notification-info`.
pub const CONTAINER_STYLE_NOTIFICATION_INFO: &str = "notification-info";

/// The `container` style `notification-success`.
pub const CONTAINER_STYLE_NOTIFICATION_SUCCESS: &str = "notification-success";

/// The `container` style `notification-warning`.
pub const CONTAINER_STYLE_NOTIFICATION_WARNING: &str = "notification-warning";

/// The `container` style `notification-danger`.
pub const CONTAINER_STYLE_NOTIFICATION_DANGER: &str = "notification-danger";

/// Every style that the widget is registered for.
pub const NOTIFICATION_STYLES: [&str; 11] = [
    CONTAINER_STYLE_NOTIFICATION,
    CONTAINER_STYLE_NOTIFICATION_WHITE,
    CONTAINER_STYLE_NOTIFICATION_LIGHT,
    CONTAINER_STYLE_NOTIFICATION_DARK,
    CONTAINER_STYLE_NOTIFICATION_BLACK,
    CONTAINER_STYLE_NOTIFICATION_TEXT,
    CONTAINER_STYLE_NOTIFICATION_PRIMARY,
    CONTAINER_STYLE_NOTIFICATION_INFO,
    CONTAINER_STYLE_NOTIFICATION_SUCCESS,
    CONTAINER_STYLE_NOTIFICATION_WARNING,
    CONTAINER_STYLE_NOTIFICATION_DANGER,
];

/// The property for whether a notification is in a softer version of its color: a Boolean.
pub const NOTIFICATION_PROP_LIGHT: &str = "light";

/// Slot: the notification's content.
pub const NOTIFICATION_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: a delete button, which Bulma puts in the notification's top right corner.
pub const NOTIFICATION_SLOT_DELETE: &str = "delete";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const NOTIFICATION_SLOTS: [&str; 1] = [NOTIFICATION_SLOT_DELETE];

/// Renders a container as Bulma's `notification`: a colored block that tells the user
/// something, with its content, and a [delete](crate::design_system::render_delete)
/// button, in its [`delete`](NOTIFICATION_SLOT_DELETE) slot, in its corner.
/// The style is `notification`, in Bulma's default color, or `notification` and a color, separated
/// by a hyphen, as in `notification-primary` ([`CONTAINER_STYLE_NOTIFICATION_PRIMARY`]): see
/// [`NOTIFICATION_STYLES`].
///
/// The [`NOTIFICATION_PROP_LIGHT`] property is Bulma's class for a softer version of the
/// color, and the [`class`](retrace_dioxus::PROP_CLASS) is the notification's.
pub fn render_notification(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let colors = match style {
        "notification-white" => "is-white",
        "notification-light" => "is-light",
        "notification-dark" => "is-dark",
        "notification-black" => "is-black",
        "notification-text" => "is-text",
        "notification-primary" => "is-primary",
        "notification-info" => "is-info",
        "notification-success" => "is-success",
        "notification-warning" => "is-warning",
        "notification-danger" => "is-danger",
        _ => "",
    };
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("notification"), retrace_core::PropValue::from(colors), if retrace_dioxus::truthy(&element.prop(NOTIFICATION_PROP_LIGHT)) { retrace_core::PropValue::from("is-light") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(NOTIFICATION_SLOT_DELETE).render()}
            {element.slot(NOTIFICATION_SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`NOTIFICATION_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/notification.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/notification.scss");
    for style in NOTIFICATION_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_notification),
        );
    }
}
