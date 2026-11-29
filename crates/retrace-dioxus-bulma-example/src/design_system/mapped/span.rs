//! Typography: `<span>`s.
//!
//! Generated from the widget mapping `span.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `span`.
pub const CONTAINER_STYLE_SPAN: &str = "span";

/// Every style that the widget is registered for.
pub const SPAN_STYLES: [&str; 1] = [CONTAINER_STYLE_SPAN];

/// Renders a container as an HTML `<span>`, a run of text with no meaning of its own,
/// for its class, with its content: the `span` style ([`CONTAINER_STYLE_SPAN`]).  It
/// replaces the presenter's own [typographic
/// container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<span>`'s.
pub fn render_span(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        span {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SPAN_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in SPAN_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_span));
    }
}
