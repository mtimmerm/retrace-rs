//! Typography: `<sup>`s.
//!
//! Generated from the widget mapping `superscript.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `sup`.
pub const CONTAINER_STYLE_SUP: &str = "sup";

/// Every style that the widget is registered for.
pub const SUPERSCRIPT_STYLES: [&str; 1] = [CONTAINER_STYLE_SUP];

/// Renders a container as an HTML `<sup>`, a superscript, with its content: the `sup`
/// style ([`CONTAINER_STYLE_SUP`]).  It replaces the presenter's own [typographic
/// container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<sup>`'s.
pub fn render_superscript(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        sup {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SUPERSCRIPT_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in SUPERSCRIPT_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_superscript),
        );
    }
}
