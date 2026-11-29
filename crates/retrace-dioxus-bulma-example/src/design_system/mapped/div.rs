//! Typography: `<div>`s.
//!
//! Generated from the widget mapping `div.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `div`.
pub const CONTAINER_STYLE_DIV: &str = "div";

/// Every style that the widget is registered for.
pub const DIV_STYLES: [&str; 1] = [CONTAINER_STYLE_DIV];

/// Renders a container as an HTML `<div>`, a block with no meaning of its own, for its
/// class, with its content: the `div` style ([`CONTAINER_STYLE_DIV`]).  It replaces the
/// presenter's own [typographic container](retrace_dioxus#the-typographic-containers)
/// of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_div(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`DIV_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in DIV_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_div));
    }
}
