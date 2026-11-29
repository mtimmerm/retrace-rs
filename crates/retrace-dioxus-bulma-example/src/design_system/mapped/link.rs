//! Typography: links, `<a>`s, in Bulma's link color.
//!
//! Generated from the widget mapping `link.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `link`.
pub const CONTAINER_STYLE_LINK: &str = "link";

/// Every style that the widget is registered for.
pub const LINK_STYLES: [&str; 1] = [CONTAINER_STYLE_LINK];

/// The property for the URL a link goes to.
pub const LINK_PROP_HREF: &str = "href";

/// Renders a container as an HTML `<a>`, with its content: a link, which goes to its
/// [`href`](LINK_PROP_HREF), in Bulma's link color: the `link` style
/// ([`CONTAINER_STYLE_LINK`]).  It replaces the presenter's own
/// [link](retrace_dioxus::CONTAINER_STYLE_LINK).  A link that acts as a button, rather
/// than going anywhere, is a [link button](crate::design_system::render_link_button).
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<a>`'s.
pub fn render_link(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        a {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "href": retrace_dioxus::attribute(element.prop(LINK_PROP_HREF)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`LINK_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in LINK_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_link));
    }
}
