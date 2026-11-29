//! Menu lists: the lists of items in [Bulma's menu](https://bulma.io/documentation/components/menu/)s.
//!
//! Generated from the widget mapping `menu_list.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button+` style `menu`.
pub const BUTTON_GROUP_STYLE_MENU: &str = "menu";

/// Every style that the widget is registered for.
pub const MENU_LIST_STYLES: [&str; 1] = [BUTTON_GROUP_STYLE_MENU];

/// Renders a button group as a list of items in Bulma's
/// [menu](crate::design_system::render_menu): the `menu` style
/// ([`BUTTON_GROUP_STYLE_MENU`]).  The element's label slot is the list's label, above
/// it, which isn't shown when it has no content, and its buttons, in its main slot, are
/// the list's [items](crate::design_system::render_menu_item), in the same style.  Its
/// icon and description slots aren't shown.  The [`class`](retrace_dioxus::PROP_CLASS)
/// is the `<div>`'s that holds the label and the list.
pub fn render_menu_list(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                p {
                    "class": "menu-label",
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            ul {
                "class": "menu-list",
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`MENU_LIST_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/menu.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/menu.scss");
    for style in MENU_LIST_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON_GROUP,
            style,
            Arc::new(render_menu_list),
        );
    }
}
