//! Dividers: [`<wa-divider>`](https://webawesome.com/docs/components/divider).
//!
//! Generated from the widget mapping `divider.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `display` style, after `divider-`, separated from the others by `-`.
pub const DIVIDER_ORIENTATIONS: [&str; 2] = ["h", "v"];

/// The `display` style `divider-h`.
pub const DISPLAY_STYLE_DIVIDER_H: &str = "divider-h";

/// The `display` style `divider-v`.
pub const DISPLAY_STYLE_DIVIDER_V: &str = "divider-v";

/// Every style that the widget is registered for.
pub const DIVIDER_STYLES: [&str; 2] = [DISPLAY_STYLE_DIVIDER_H, DISPLAY_STYLE_DIVIDER_V];

/// The property for a label shown on a divider's line: a string.
pub const DIVIDER_PROP_TEXT: &str = "text";

/// The property for where a divider's label sits along its line: `start`, `center`
/// (the default), or `end`.
pub const DIVIDER_PROP_LABEL_PLACEMENT: &str = "labelPlacement";

/// Renders a divider as a `<wa-divider>`: a horizontal or vertical line that separates
/// or groups the elements around it.
///
/// The style is the divider's orientation: `divider-h` ([`DISPLAY_STYLE_DIVIDER_H`]) for
/// a horizontal line, or `divider-v` ([`DISPLAY_STYLE_DIVIDER_V`]) for a vertical one.
/// Its [`DIVIDER_PROP_TEXT`] is a label shown on the line, and its
/// [`DIVIDER_PROP_LABEL_PLACEMENT`] property is passed on when it is set, and its
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-divider`'s.
pub fn render_divider(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let mut parts = style.split('-').skip(1);
    let orientations = match parts.next().unwrap_or_default() {
        "h" => "horizontal",
        "v" => "vertical",
        other => other,
    };
    rsx! {
        wa-divider {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "orientation": retrace_dioxus::attribute(retrace_core::PropValue::from(orientations)),
            "label-placement": retrace_dioxus::attribute(element.prop(DIVIDER_PROP_LABEL_PLACEMENT)),
            {retrace_dioxus::text_of(&element.prop(DIVIDER_PROP_TEXT)).unwrap_or_default()}
        }
    }
}

/// Register the widget for each style in [`DIVIDER_STYLES`], with `registration`, and install
/// what it is made of: `divider`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "divider");
    for style in DIVIDER_STYLES {
        registration.register(retrace_core::IFACE_DISPLAY, style, Arc::new(render_divider));
    }
}
