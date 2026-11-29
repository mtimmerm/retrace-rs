//! Containers: [Bulma's container](https://bulma.io/documentation/layout/container/)s.
//!
//! Generated from the widget mapping `container.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `container`.
pub const CONTAINER_STYLE_CONTAINER: &str = "container";

/// Every style that the widget is registered for.
pub const CONTAINER_STYLES: [&str; 1] = [CONTAINER_STYLE_CONTAINER];

/// The property for a container's width: Bulma's, `widescreen` or `fullhd`, full
/// width below that breakpoint, `max-tablet`, `max-desktop`, or `max-widescreen`, no
/// wider than that breakpoint's container, or `fluid`, full width with margins.  By
/// default, it is as wide as the breakpoint the window is at allows.
pub const CONTAINER_PROP_WIDTH: &str = "width";

/// Renders a container as Bulma's `container`: a `<div>` that centers its content
/// horizontally, no wider than a breakpoint's width: the `container` style
/// ([`CONTAINER_STYLE_CONTAINER`]).  The [`CONTAINER_PROP_WIDTH`] property is Bulma's
/// class for it, and the [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_container(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("container"), if retrace_dioxus::truthy(&element.prop(CONTAINER_PROP_WIDTH)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("is-"), element.prop(CONTAINER_PROP_WIDTH)]) } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`CONTAINER_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/container.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/container.scss");
    for style in CONTAINER_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_container),
        );
    }
}
