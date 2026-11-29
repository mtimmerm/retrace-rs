//! Typography: `<p>`s.
//!
//! Generated from the widget mapping `para.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `para`.
pub const CONTAINER_STYLE_PARA: &str = "para";

/// Every style that the widget is registered for.
pub const PARA_STYLES: [&str; 1] = [CONTAINER_STYLE_PARA];

/// Renders a container as an HTML `<p>`, a paragraph, with its content: the `para`
/// style ([`CONTAINER_STYLE_PARA`]).  It replaces the presenter's own [typographic
/// container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<p>`'s.
pub fn render_para(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        p {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`PARA_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in PARA_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_para));
    }
}
