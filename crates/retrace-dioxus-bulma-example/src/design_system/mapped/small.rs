//! Typography: `<small>`s.
//!
//! Generated from the widget mapping `small.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `small`.
pub const CONTAINER_STYLE_SMALL: &str = "small";

/// Every style that the widget is registered for.
pub const SMALL_STYLES: [&str; 1] = [CONTAINER_STYLE_SMALL];

/// Renders a container as an HTML `<small>`, side comments, like fine print, in smaller
/// text, with its content: the `small` style ([`CONTAINER_STYLE_SMALL`]).  It replaces
/// the presenter's own [typographic
/// container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<small>`'s.
pub fn render_small(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        small {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SMALL_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in SMALL_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_small));
    }
}
