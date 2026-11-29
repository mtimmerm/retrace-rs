//! Page layouts: a whole application page, with a header, navigation, and main content.
//!
//! Generated from the widget mapping `page.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `page`.
pub const CONTAINER_STYLE_PAGE: &str = "page";

/// Every style that the widget is registered for.
pub const PAGE_STYLES: [&str; 1] = [CONTAINER_STYLE_PAGE];

/// Slot: the page's main content.
pub const PAGE_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the header across the top of the page.
pub const PAGE_SLOT_HEADER: &str = "header";

/// Slot: the navigation down the side of the page, like a menu.
pub const PAGE_SLOT_NAVIGATION: &str = "navigation";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const PAGE_SLOTS: [&str; 2] = [PAGE_SLOT_HEADER, PAGE_SLOT_NAVIGATION];

/// Renders a container as a whole application page: the `page` style
/// ([`CONTAINER_STYLE_PAGE`]).  The page fills the space it is offered, like an app's
/// window, with its [header](PAGE_SLOT_HEADER) across the top, its
/// [navigation](PAGE_SLOT_NAVIGATION) down the side, and its main content beside it.
/// The navigation and the main content scroll on their own, so the header stays put.
/// The header and navigation aren't shown when they have no content.
///
/// The layout is the app's stylesheet's, in Bulma's colors.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the page's.
pub fn render_page(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-page"), element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(PAGE_SLOT_HEADER).is_empty() {
                header {
                    "class": "retrace-page-header",
                    {element.slot(PAGE_SLOT_HEADER).render()}
                }
            }
            div {
                "class": "retrace-page-body",
                if !element.slot(PAGE_SLOT_NAVIGATION).is_empty() {
                    nav {
                        "class": "retrace-page-navigation",
                        {element.slot(PAGE_SLOT_NAVIGATION).render()}
                    }
                }
                main {
                    "class": "retrace-page-main",
                    {element.slot(PAGE_SLOT_MAIN).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`PAGE_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in PAGE_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_page));
    }
}
