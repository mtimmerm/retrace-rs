//! Boxes: [Bulma's box](https://bulma.io/documentation/elements/box/)es.
//!
//! Generated from the widget mapping `box_element.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `box`.
pub const CONTAINER_STYLE_BOX: &str = "box";

/// Every style that the widget is registered for.
pub const BOX_STYLES: [&str; 1] = [CONTAINER_STYLE_BOX];

/// Renders a container as Bulma's `box`: a white (or, in the dark theme, dark) box with
/// a shadow, rounded corners, and padding, around its content: the `box` style
/// ([`CONTAINER_STYLE_BOX`]).  The [`class`](retrace_dioxus::PROP_CLASS) is the box's.
pub fn render_box_element(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("box"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`BOX_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/box.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/box.scss");
    for style in BOX_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_box_element),
        );
    }
}
