//! Typography: `<cite>`s.
//!
//! Generated from the widget mapping `cite.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `cite`.
pub const CONTAINER_STYLE_CITE: &str = "cite";

/// Every style that the widget is registered for.
pub const CITE_STYLES: [&str; 1] = [CONTAINER_STYLE_CITE];

/// Renders a container as an HTML `<cite>`, the title, or author, of a cited work, with
/// its content: the `cite` style ([`CONTAINER_STYLE_CITE`]).  It replaces the
/// presenter's own [typographic container](retrace_dioxus#the-typographic-containers)
/// of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<cite>`'s.
pub fn render_cite(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        cite {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`CITE_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in CITE_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_cite));
    }
}
