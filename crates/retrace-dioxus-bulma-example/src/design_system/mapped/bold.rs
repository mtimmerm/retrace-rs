//! Typography: `<strong>`s.
//!
//! Generated from the widget mapping `bold.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `b`.
pub const CONTAINER_STYLE_B: &str = "b";

/// Every style that the widget is registered for.
pub const BOLD_STYLES: [&str; 1] = [CONTAINER_STYLE_B];

/// Renders a container as an HTML `<strong>`, text of strong importance, in bold, with
/// its content: the `b` style ([`CONTAINER_STYLE_B`]).  It replaces the presenter's own
/// [typographic container](retrace_dioxus#the-typographic-containers) of that name.
/// Bulma's base styles make it bold, in the theme's strong text color.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<strong>`'s.
pub fn render_bold(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        strong {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`BOLD_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in BOLD_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_bold));
    }
}
