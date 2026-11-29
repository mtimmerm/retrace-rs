//! Typography: `<code>`s.
//!
//! Generated from the widget mapping `code.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `code`.
pub const CONTAINER_STYLE_CODE: &str = "code";

/// Every style that the widget is registered for.
pub const CODE_STYLES: [&str; 1] = [CONTAINER_STYLE_CODE];

/// Renders a container as an HTML `<code>`, a fragment of code, with its content: the
/// `code` style ([`CONTAINER_STYLE_CODE`]).  It replaces the presenter's own
/// [typographic container](retrace_dioxus#the-typographic-containers) of that name.
/// Bulma's base styles give it its monospaced font, on a background, in the danger
/// color.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<code>`'s.
pub fn render_code(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        code {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`CODE_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in CODE_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_code));
    }
}
