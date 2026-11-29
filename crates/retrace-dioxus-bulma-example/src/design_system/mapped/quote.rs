//! Typography: `<q>`s.
//!
//! Generated from the widget mapping `quote.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `q`.
pub const CONTAINER_STYLE_Q: &str = "q";

/// Every style that the widget is registered for.
pub const QUOTE_STYLES: [&str; 1] = [CONTAINER_STYLE_Q];

/// Renders a container as an HTML `<q>`, a short quotation, inline, in quotation marks,
/// with its content: the `q` style ([`CONTAINER_STYLE_Q`]).  It replaces the
/// presenter's own [typographic container](retrace_dioxus#the-typographic-containers)
/// of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<q>`'s.
pub fn render_quote(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        q {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`QUOTE_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in QUOTE_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_quote));
    }
}
