//! Blocks: [Bulma's block](https://bulma.io/documentation/elements/block/)s.
//!
//! Generated from the widget mapping `block.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `block`.
pub const CONTAINER_STYLE_BLOCK: &str = "block";

/// Every style that the widget is registered for.
pub const BLOCK_STYLES: [&str; 1] = [CONTAINER_STYLE_BLOCK];

/// Renders a container as Bulma's `block`: a `<div>` that spaces itself from the block
/// after it, with Bulma's block spacing: the `block` style ([`CONTAINER_STYLE_BLOCK`]).
/// The [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_block(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("block"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`BLOCK_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/block.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/block.scss");
    for style in BLOCK_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_block));
    }
}
