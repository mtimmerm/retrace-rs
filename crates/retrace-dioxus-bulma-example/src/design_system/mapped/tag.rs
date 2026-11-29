//! Tags: [Bulma's tag](https://bulma.io/documentation/elements/tag/)s.
//!
//! Generated from the widget mapping `tag.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, after `tag-`, separated from the others by `-`.
pub const TAG_COLORS: [&str; 10] = [
    "white", "light", "dark", "black", "text", "primary", "info", "success", "warning", "danger",
];

/// The `container` style `tag`.
pub const CONTAINER_STYLE_TAG: &str = "tag";

/// The `container` style `tag-white`.
pub const CONTAINER_STYLE_TAG_WHITE: &str = "tag-white";

/// The `container` style `tag-light`.
pub const CONTAINER_STYLE_TAG_LIGHT: &str = "tag-light";

/// The `container` style `tag-dark`.
pub const CONTAINER_STYLE_TAG_DARK: &str = "tag-dark";

/// The `container` style `tag-black`.
pub const CONTAINER_STYLE_TAG_BLACK: &str = "tag-black";

/// The `container` style `tag-text`.
pub const CONTAINER_STYLE_TAG_TEXT: &str = "tag-text";

/// The `container` style `tag-primary`.
pub const CONTAINER_STYLE_TAG_PRIMARY: &str = "tag-primary";

/// The `container` style `tag-info`.
pub const CONTAINER_STYLE_TAG_INFO: &str = "tag-info";

/// The `container` style `tag-success`.
pub const CONTAINER_STYLE_TAG_SUCCESS: &str = "tag-success";

/// The `container` style `tag-warning`.
pub const CONTAINER_STYLE_TAG_WARNING: &str = "tag-warning";

/// The `container` style `tag-danger`.
pub const CONTAINER_STYLE_TAG_DANGER: &str = "tag-danger";

/// Every style that the widget is registered for.
pub const TAG_STYLES: [&str; 11] = [
    CONTAINER_STYLE_TAG,
    CONTAINER_STYLE_TAG_WHITE,
    CONTAINER_STYLE_TAG_LIGHT,
    CONTAINER_STYLE_TAG_DARK,
    CONTAINER_STYLE_TAG_BLACK,
    CONTAINER_STYLE_TAG_TEXT,
    CONTAINER_STYLE_TAG_PRIMARY,
    CONTAINER_STYLE_TAG_INFO,
    CONTAINER_STYLE_TAG_SUCCESS,
    CONTAINER_STYLE_TAG_WARNING,
    CONTAINER_STYLE_TAG_DANGER,
];

/// The property for a tag's size: `normal` (the default), `medium`, or `large`.
pub const TAG_PROP_SIZE: &str = "size";

/// The property for whether a tag has rounded ends: a Boolean.
pub const TAG_PROP_ROUNDED: &str = "rounded";

/// The property for whether a tag is in a softer version of its color: a Boolean.
pub const TAG_PROP_LIGHT: &str = "light";

/// Renders a container as Bulma's `tag`: a small colored label, in a `<span>`, with its
/// content, like a status or a category.  The style is `tag`, in Bulma's default color, or `tag` and a color, separated
/// by a hyphen, as in `tag-primary` ([`CONTAINER_STYLE_TAG_PRIMARY`]): see
/// [`TAG_STYLES`].
///
/// The [`TAG_PROP_SIZE`], [`TAG_PROP_ROUNDED`], and [`TAG_PROP_LIGHT`] properties are
/// Bulma's classes for them, and the [`class`](retrace_dioxus::PROP_CLASS) is the
/// tag's.
pub fn render_tag(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let colors = match style {
        "tag-white" => "is-white",
        "tag-light" => "is-light",
        "tag-dark" => "is-dark",
        "tag-black" => "is-black",
        "tag-text" => "is-text",
        "tag-primary" => "is-primary",
        "tag-info" => "is-info",
        "tag-success" => "is-success",
        "tag-warning" => "is-warning",
        "tag-danger" => "is-danger",
        _ => "",
    };
    rsx! {
        span {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("tag"), retrace_core::PropValue::from(colors), match retrace_dioxus::text_of(&element.prop(TAG_PROP_SIZE)).as_deref() { Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(TAG_PROP_ROUNDED)) { retrace_core::PropValue::from("is-rounded") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(TAG_PROP_LIGHT)) { retrace_core::PropValue::from("is-light") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`TAG_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/tag.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/tag.scss");
    for style in TAG_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_tag));
    }
}
