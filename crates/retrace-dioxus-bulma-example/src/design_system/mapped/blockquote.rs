//! Typography: block quotations, in [Bulma's content](https://bulma.io/documentation/elements/content/) style.
//!
//! Generated from the widget mapping `blockquote.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `blockquote`.
pub const CONTAINER_STYLE_BLOCKQUOTE: &str = "blockquote";

/// Every style that the widget is registered for.
pub const BLOCKQUOTE_STYLES: [&str; 1] = [CONTAINER_STYLE_BLOCKQUOTE];

/// Renders a container as an HTML `<blockquote>`, with its content: a quotation, set
/// apart from the text around it: the `blockquote` style
/// ([`CONTAINER_STYLE_BLOCKQUOTE`]).  It replaces the presenter's own
/// [typographic container](retrace_dioxus#the-typographic-containers) of that name.
/// Bulma only styles block quotations in its `content` class, on a background, with a
/// border down the side, so the `<blockquote>` is in a `<div>` with that class.
///
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_blockquote(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("content"), element.prop(retrace_dioxus::PROP_CLASS)])),
            blockquote {
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`BLOCKQUOTE_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/content.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/content.scss");
    for style in BLOCKQUOTE_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_blockquote),
        );
    }
}
