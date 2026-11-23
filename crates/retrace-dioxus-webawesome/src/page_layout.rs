//! Page layouts: [`<wa-page>`](https://webawesome.com/docs/components/page).
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use dioxus::prelude::*;
use retrace::{IFACE_CONTAINER, SLOT_MAIN};
use retrace_dioxus::{DioxusAppRegistration, ElementRef};

use crate::assets::install_component;
use crate::attributes::{flag_attribute, text_attribute};

/// The style of a [`container`](IFACE_CONTAINER) that is a page layout: `page`.
pub const CONTAINER_STYLE_PAGE: &str = "page";

/// Slot: the page's main content, `<wa-page>`'s default slot.  This is a container's
/// main slot ([`SLOT_MAIN`]), its [`content`](retrace::ContainerControl::content).
pub const PAGE_SLOT_MAIN: &str = SLOT_MAIN;

/// Slot: the banner shown above the header.  It isn't shown when it has no content.
pub const PAGE_SLOT_BANNER: &str = "banner";

/// Slot: the header at the top of the page, below the banner if there is one.  It isn't
/// shown when it has no content.
pub const PAGE_SLOT_HEADER: &str = "header";

/// Slot: a subheader, below the header: a good place for breadcrumbs, say.
pub const PAGE_SLOT_SUBHEADER: &str = "subheader";

/// Slot: the left side of the page.  Content here replaces the
/// [navigation](PAGE_SLOT_NAVIGATION), and handles navigation itself, though the
/// navigation toggle still works.  It sticks to the top as the page scrolls.
pub const PAGE_SLOT_MENU: &str = "menu";

/// Slot: the header of the navigation area, which on a narrow (mobile) page is the
/// header of the navigation drawer.
pub const PAGE_SLOT_NAVIGATION_HEADER: &str = "navigation-header";

/// Slot: the navigation area, on the left side of the page unless the
/// [menu](PAGE_SLOT_MENU) is used.  It sticks to the top as the page scrolls.  On a
/// narrow (mobile) page, it is in a drawer that the navigation toggle opens.
pub const PAGE_SLOT_NAVIGATION: &str = "navigation";

/// Slot: the footer of the navigation area, which on a narrow (mobile) page is the
/// footer of the navigation drawer.
pub const PAGE_SLOT_NAVIGATION_FOOTER: &str = "navigation-footer";

/// Slot: a button of your own to toggle the navigation drawer, in place of the default
/// one, a button with a "bars" icon.
pub const PAGE_SLOT_NAVIGATION_TOGGLE: &str = "navigation-toggle";

/// Slot: an icon of your own for the default navigation toggle, in place of its "bars"
/// icon.
pub const PAGE_SLOT_NAVIGATION_TOGGLE_ICON: &str = "navigation-toggle-icon";

/// Slot: a header shown inline above the main content.
pub const PAGE_SLOT_MAIN_HEADER: &str = "main-header";

/// Slot: a footer shown inline below the main content.
pub const PAGE_SLOT_MAIN_FOOTER: &str = "main-footer";

/// Slot: the right side of the page, typically for a table of contents.  It sticks to
/// the top as the page scrolls.
pub const PAGE_SLOT_ASIDE: &str = "aside";

/// Slot: a "skip to content" link of your own, in place of the default one, or more
/// "skip to" links beside it.
pub const PAGE_SLOT_SKIP_TO_CONTENT: &str = "skip-to-content";

/// Slot: the page's footer, which is always below the viewport, so the page always
/// scrolls.
pub const PAGE_SLOT_FOOTER: &str = "footer";

/// The slots of a page layout besides its main content, in the order they are rendered:
/// each is a named slot of `<wa-page>`.
pub const PAGE_SLOTS: [&str; 14] = [
    PAGE_SLOT_BANNER,
    PAGE_SLOT_HEADER,
    PAGE_SLOT_SUBHEADER,
    PAGE_SLOT_MENU,
    PAGE_SLOT_NAVIGATION_HEADER,
    PAGE_SLOT_NAVIGATION,
    PAGE_SLOT_NAVIGATION_FOOTER,
    PAGE_SLOT_NAVIGATION_TOGGLE,
    PAGE_SLOT_NAVIGATION_TOGGLE_ICON,
    PAGE_SLOT_MAIN_HEADER,
    PAGE_SLOT_MAIN_FOOTER,
    PAGE_SLOT_ASIDE,
    PAGE_SLOT_SKIP_TO_CONTENT,
    PAGE_SLOT_FOOTER,
];

/// The property for the page width below which the page is narrow (mobile): the
/// navigation collapses into a drawer, opened by the navigation toggle.  A number of
/// pixels, or a CSS length.  Web Awesome's default is 768 pixels.
pub const PAGE_PROP_MOBILE_BREAKPOINT: &str = "mobileBreakpoint";

/// The property for which side of a narrow (mobile) page the navigation drawer opens
/// on: `start` (the default) or `end`.
pub const PAGE_PROP_NAVIGATION_PLACEMENT: &str = "navigationPlacement";

/// The property for which of the banner, header, and subheader don't stick to the top
/// as the page scrolls: a space-separated list of `banner`, `header`, and `subheader`.
pub const PAGE_PROP_DISABLE_STICKY: &str = "disableSticky";

/// The property for whether the default navigation toggle is hidden: a Boolean.
/// Web Awesome hides it itself when the navigation toggle slot has content.
pub const PAGE_PROP_DISABLE_NAVIGATION_TOGGLE: &str = "disableNavigationToggle";

/// The style of a page layout: it fills the space it's offered, and scrolls its content
/// itself, so that its banner, header, and subheader stick to its top.  A `<wa-page>` is
/// made to be a whole HTML page, scrolled by the document; a window of an app doesn't
/// scroll.
const FILL_STYLE: &str = "width: 100%; height: 100%; overflow: auto; box-sizing: border-box;";

/// Renders a page layout as a `<wa-page>`: the scaffold of a whole application page,
/// with a header, navigation, main content, an aside, a footer, and so on.  It fills the
/// space it's offered, like an app's window, and scrolls its content itself.
///
/// The element's main slot is the page's main content, and each of its other slots,
/// named for `<wa-page>`'s slots, is that slot: see [`PAGE_SLOTS`].  A slot is only
/// filled when it has content, since `<wa-page>` leaves out some regions, like the banner
/// and header, when they are empty.  The [`PAGE_PROP_MOBILE_BREAKPOINT`],
/// [`PAGE_PROP_NAVIGATION_PLACEMENT`], [`PAGE_PROP_DISABLE_STICKY`], and
/// [`PAGE_PROP_DISABLE_NAVIGATION_TOGGLE`] properties are passed on when they are set,
/// and the [`class`](retrace_dioxus::PROP_CLASS) is the `wa-page`'s.
pub fn render_page_layout(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    let class = Some(element.classes("")).filter(|class| !class.is_empty());
    let slots = PAGE_SLOTS
        .iter()
        .map(|name| (*name, element.slot(name)))
        .filter(|(_, slot)| !slot.is_empty());
    rsx! {
        wa-page {
            class,
            style: FILL_STYLE,
            "mobile-breakpoint": text_attribute(&element, PAGE_PROP_MOBILE_BREAKPOINT),
            "navigation-placement": text_attribute(&element, PAGE_PROP_NAVIGATION_PLACEMENT),
            "disable-sticky": text_attribute(&element, PAGE_PROP_DISABLE_STICKY),
            "disable-navigation-toggle": flag_attribute(&element, PAGE_PROP_DISABLE_NAVIGATION_TOGGLE),
            for (name , slot) in slots {
                div { key: "{name}", slot: name, {slot.render()} }
            }
            {element.slot(PAGE_SLOT_MAIN).render()}
        }
    }
}

/// Register the page layout, the [`container`](IFACE_CONTAINER) style
/// [`CONTAINER_STYLE_PAGE`], and install the module of `<wa-page>`, which it is made of.
pub(crate) fn register(registration: &mut dyn DioxusAppRegistration) {
    install_component(registration, "page");
    registration.register(
        IFACE_CONTAINER,
        CONTAINER_STYLE_PAGE,
        Arc::new(render_page_layout),
    );
}
