//! Typography: `<mark>`s.
//!
//! Generated from the widget mapping `mark.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `mark`.
pub const CONTAINER_STYLE_MARK: &str = "mark";

/// Every style that the widget is registered for.
pub const MARK_STYLES: [&str; 1] = [CONTAINER_STYLE_MARK];

/// Renders a container as an HTML `<mark>`, marked, or highlighted, text, with its
/// content: the `mark` style ([`CONTAINER_STYLE_MARK`]).  It replaces the presenter's
/// own [typographic container](retrace_dioxus#the-typographic-containers) of that name.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<mark>`'s.
pub fn render_mark(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        mark {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`MARK_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in MARK_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_mark));
    }
}
