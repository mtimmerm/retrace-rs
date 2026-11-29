//! Headings, in [Bulma's title](https://bulma.io/documentation/elements/title/) style.
//!
//! Generated from the widget mapping `title.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, separated from the others by `-`.
pub const TITLE_LEVELS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];

/// The `container` style `h1`.
pub const CONTAINER_STYLE_H1: &str = "h1";

/// The `container` style `h2`.
pub const CONTAINER_STYLE_H2: &str = "h2";

/// The `container` style `h3`.
pub const CONTAINER_STYLE_H3: &str = "h3";

/// The `container` style `h4`.
pub const CONTAINER_STYLE_H4: &str = "h4";

/// The `container` style `h5`.
pub const CONTAINER_STYLE_H5: &str = "h5";

/// The `container` style `h6`.
pub const CONTAINER_STYLE_H6: &str = "h6";

/// Every style that the widget is registered for.
pub const TITLE_STYLES: [&str; 6] = [
    CONTAINER_STYLE_H1,
    CONTAINER_STYLE_H2,
    CONTAINER_STYLE_H3,
    CONTAINER_STYLE_H4,
    CONTAINER_STYLE_H5,
    CONTAINER_STYLE_H6,
];

/// The property for a heading's size, which is Bulma's for its level unless this is
/// set: one of Bulma's title sizes, 1 (the largest) to 7.
pub const TITLE_PROP_SIZE: &str = "size";

/// Renders a container as a heading, with Bulma's `title` class: the styles `h1` to
/// `h6`, as in [`CONTAINER_STYLE_H2`], which replace the presenter's own
/// [typographic containers](retrace_dioxus#the-typographic-containers) of those names,
/// whose headings Bulma's reset leaves unstyled.  The heading is a `<p>` with the
/// `heading` role, and its level, as Bulma's headings often are, so that one widget
/// renders every level.
///
/// A heading's size is Bulma's for its level, as in `is-2` for `h2`, unless its
/// [`size`](TITLE_PROP_SIZE) property is set.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the heading's.
pub fn render_title(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let mut parts = style.split('-');
    let levels = match parts.next().unwrap_or_default() {
        "h1" => "1",
        "h2" => "2",
        "h3" => "3",
        "h4" => "4",
        "h5" => "5",
        "h6" => "6",
        other => other,
    };
    rsx! {
        p {
            "role": "heading",
            "aria-level": retrace_dioxus::attribute(retrace_core::PropValue::from(levels)),
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("title"), retrace_dioxus::concat(&[retrace_core::PropValue::from("is-"), retrace_dioxus::first_truthy([element.prop(TITLE_PROP_SIZE), retrace_core::PropValue::from(levels)])]), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`TITLE_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/title.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/title.scss");
    for style in TITLE_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_title));
    }
}
