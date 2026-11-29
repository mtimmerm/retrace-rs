//! Typography: `<em>`s.
//!
//! Generated from the widget mapping `emphasis.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `i`.
pub const CONTAINER_STYLE_I: &str = "i";

/// Every style that the widget is registered for.
pub const EMPHASIS_STYLES: [&str; 1] = [CONTAINER_STYLE_I];

/// Renders a container as an HTML `<em>`, emphasized text, in italics, with its
/// content: the `i` style ([`CONTAINER_STYLE_I`]).  It replaces the presenter's own
/// [typographic container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<em>`'s.
pub fn render_emphasis(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        em {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`EMPHASIS_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in EMPHASIS_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_emphasis),
        );
    }
}
