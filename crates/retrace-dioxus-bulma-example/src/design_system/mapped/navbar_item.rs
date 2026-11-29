//! Navbar items: the items of [Bulma's navbar](https://bulma.io/documentation/components/navbar/)s that aren't links.
//!
//! Generated from the widget mapping `navbar_item.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `navbar-item`.
pub const CONTAINER_STYLE_NAVBAR_ITEM: &str = "navbar-item";

/// Every style that the widget is registered for.
pub const NAVBAR_ITEM_STYLES: [&str; 1] = [CONTAINER_STYLE_NAVBAR_ITEM];

/// Renders a container as an item of a [navbar](crate::design_system::render_navbar): a
/// `<div>` with Bulma's `navbar-item` class, for content that isn't a link, like the
/// app's name in the brand, or a button: the `navbar-item` style
/// ([`CONTAINER_STYLE_NAVBAR_ITEM`]).  The [`class`](retrace_dioxus::PROP_CLASS) is the
/// `<div>`'s.
pub fn render_navbar_item(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("navbar-item"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`NAVBAR_ITEM_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/navbar.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/navbar.scss");
    for style in NAVBAR_ITEM_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_navbar_item),
        );
    }
}
