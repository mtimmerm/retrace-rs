//! Menus: [Bulma's menu](https://bulma.io/documentation/components/menu/)s.
//!
//! Generated from the widget mapping `menu.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `menu`.
pub const CONTAINER_STYLE_MENU: &str = "menu";

/// Every style that the widget is registered for.
pub const MENU_STYLES: [&str; 1] = [CONTAINER_STYLE_MENU];

/// Renders a container as Bulma's menu, for navigation: the `menu` style
/// ([`CONTAINER_STYLE_MENU`]).  Its content is usually its
/// [lists](crate::design_system::render_menu_list), each with a label, of
/// [items](crate::design_system::render_menu_item).  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the menu's.
pub fn render_menu(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        aside {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("menu"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`MENU_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/menu.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/menu.scss");
    for style in MENU_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_menu));
    }
}
