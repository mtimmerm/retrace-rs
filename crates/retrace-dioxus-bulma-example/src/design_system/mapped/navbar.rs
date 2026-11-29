//! Navbars: [Bulma's navbar](https://bulma.io/documentation/components/navbar/)s.
//!
//! Generated from the widget mapping `navbar.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `navbar`.
pub const CONTAINER_STYLE_NAVBAR: &str = "navbar";

/// Every style that the widget is registered for.
pub const NAVBAR_STYLES: [&str; 1] = [CONTAINER_STYLE_NAVBAR];

/// The property for a navbar's color: one of Bulma's, as the buttons' are, like
/// `primary`.  Without one, the navbar is in the page's color.
pub const NAVBAR_PROP_COLOR: &str = "color";

/// The property for whether a navbar has more padding: a Boolean.
pub const NAVBAR_PROP_SPACED: &str = "spaced";

/// The property for whether a navbar has a shadow below it: a Boolean.
pub const NAVBAR_PROP_SHADOW: &str = "shadow";

/// Slot: the navbar's items, after its brand.
pub const NAVBAR_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the navbar's brand, at its left: the app's name, or logo, say.
pub const NAVBAR_SLOT_BRAND: &str = "brand";

/// Slot: the navbar's items at its right.
pub const NAVBAR_SLOT_END: &str = "end";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const NAVBAR_SLOTS: [&str; 2] = [NAVBAR_SLOT_BRAND, NAVBAR_SLOT_END];

/// Renders a container as Bulma's `navbar`: a bar across the top of a page, with its
/// [brand](NAVBAR_SLOT_BRAND), like the app's name or logo, at its left, then its main
/// slot's items, and its [end](NAVBAR_SLOT_END) slot's items at its right: the `navbar`
/// style ([`CONTAINER_STYLE_NAVBAR`]).  Its items are usually
/// [links](crate::design_system::render_navbar_link), buttons in the `navbar` style,
/// [dropdowns](crate::design_system::render_navbar_dropdown), expanders in the `navbar`
/// style, and [items](crate::design_system::render_navbar_item) of other content.
///
/// The navbar's menu, its main and end slots, is always shown: on a narrow screen, where
/// Bulma hides it until its "burger" button is pressed, it is shown below the brand.
/// The [`NAVBAR_PROP_COLOR`], [`NAVBAR_PROP_SPACED`], and [`NAVBAR_PROP_SHADOW`]
/// properties are Bulma's classes for them, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<nav>`'s.
pub fn render_navbar(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        nav {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("navbar"), if retrace_dioxus::truthy(&element.prop(NAVBAR_PROP_COLOR)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("is-"), element.prop(NAVBAR_PROP_COLOR)]) } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(NAVBAR_PROP_SPACED)) { retrace_core::PropValue::from("is-spaced") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(NAVBAR_PROP_SHADOW)) { retrace_core::PropValue::from("has-shadow") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "role": "navigation",
            if !element.slot(NAVBAR_SLOT_BRAND).is_empty() {
                div {
                    "class": "navbar-brand",
                    {element.slot(NAVBAR_SLOT_BRAND).render()}
                }
            }
            div {
                "class": "navbar-menu is-active",
                div {
                    "class": "navbar-start",
                    {element.slot(NAVBAR_SLOT_MAIN).render()}
                }
                div {
                    "class": "navbar-end",
                    {element.slot(NAVBAR_SLOT_END).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`NAVBAR_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/navbar.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/navbar.scss");
    for style in NAVBAR_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_navbar),
        );
    }
}
