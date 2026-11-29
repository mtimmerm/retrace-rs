//! Typography: `<sub>`s.
//!
//! Generated from the widget mapping `subscript.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `sub`.
pub const CONTAINER_STYLE_SUB: &str = "sub";

/// Every style that the widget is registered for.
pub const SUBSCRIPT_STYLES: [&str; 1] = [CONTAINER_STYLE_SUB];

/// Renders a container as an HTML `<sub>`, a subscript, with its content: the `sub`
/// style ([`CONTAINER_STYLE_SUB`]).  It replaces the presenter's own [typographic
/// container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<sub>`'s.
pub fn render_subscript(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        sub {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SUBSCRIPT_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in SUBSCRIPT_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_subscript),
        );
    }
}
