//! Page layouts: [`<wa-page>`](https://webawesome.com/docs/components/page).
//!
//! Generated from the widget mapping `page_layout.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `page`.
pub const CONTAINER_STYLE_PAGE: &str = "page";

/// Every style that the widget is registered for.
pub const PAGE_STYLES: [&str; 1] = [CONTAINER_STYLE_PAGE];

/// The property for the page width below which the page is narrow (mobile): the
/// navigation collapses into a drawer, opened by the navigation toggle.  A number of
/// pixels, or a CSS length.  Web Awesome's default is 768 pixels.
pub const PAGE_PROP_MOBILE_BREAKPOINT: &str = "mobileBreakpoint";

/// The property for which side of a narrow (mobile) page the navigation drawer opens
/// on - start (the default) or end.
pub const PAGE_PROP_NAVIGATION_PLACEMENT: &str = "navigationPlacement";

/// The property for which of the banner, header, and subheader don't stick to the top
/// as the page scrolls - a space-separated list of `banner`, `header`, and `subheader`.
pub const PAGE_PROP_DISABLE_STICKY: &str = "disableSticky";

/// The property for the page's greatest width: a number of pixels, or a CSS length,
/// like `80rem`.  A wider space centers the page.  No limit, by default.
pub const PAGE_PROP_MAX_WIDTH: &str = "maxWidth";

/// The property for whether the default navigation toggle is hidden - a Boolean.
/// Web Awesome hides it itself when the navigation toggle slot has content.
pub const PAGE_PROP_DISABLE_NAVIGATION_TOGGLE: &str = "disableNavigationToggle";

/// Slot: the page's main content, `<wa-page>`'s default slot.
pub const PAGE_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the banner shown above the header.  It isn't shown when it has no content.
pub const PAGE_SLOT_BANNER: &str = "banner";

/// Slot: the header at the top of the page, below the banner if there is one.  It isn't shown when it has no content.
pub const PAGE_SLOT_HEADER: &str = "header";

/// Slot: a subheader, below the header: a good place for breadcrumbs, say.
pub const PAGE_SLOT_SUBHEADER: &str = "subheader";

/// Slot: the left side of the page.  Content here replaces the navigation slot,
/// and handles navigation itself, though the navigation toggle still works.
/// It sticks to the top as the page scrolls.
pub const PAGE_SLOT_MENU: &str = "menu";

/// Slot: the header of the navigation area, which on a narrow (mobile) page is the
/// header of the navigation drawer.
pub const PAGE_SLOT_NAVIGATION_HEADER: &str = "navigation-header";

/// Slot: the navigation area, on the left side of the page unless the
/// menu slot is used.  It sticks to the top as the page scrolls.  On a
/// narrow (mobile) page, it is in a drawer that the navigation toggle opens.
pub const PAGE_SLOT_NAVIGATION: &str = "navigation";

/// Slot: the footer of the navigation area, which on a narrow (mobile) page is the
/// footer of the navigation drawer.
pub const PAGE_SLOT_NAVIGATION_FOOTER: &str = "navigation-footer";

/// Slot: a button of your own to toggle the navigation drawer, in place of the default
/// one, a button with a "bars" icon.
pub const PAGE_SLOT_NAVIGATION_TOGGLE: &str = "navigation-toggle";

/// Slot: an icon of your own for the default navigation toggle, in place of its bars icon.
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

/// Slot: the page's footer, which is always below the viewport, so the page always scrolls.
pub const PAGE_SLOT_FOOTER: &str = "footer";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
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

/// Renders a page layout as a `<wa-page>`: the scaffold of a whole application page,
/// with a header, navigation, main content, an aside, a footer, and so on.
///
/// The element's main slot is the page's main content, and each of its other slots,
/// named for `<wa-page>`'s slots, is that slot: see [`PAGE_SLOTS`].  A slot is only
/// filled when it has content, since `<wa-page>` leaves out some regions, like the
/// banner and header, when they are empty.  The [`PAGE_PROP_MOBILE_BREAKPOINT`],
/// [`PAGE_PROP_NAVIGATION_PLACEMENT`], [`PAGE_PROP_DISABLE_STICKY`], and
/// [`PAGE_PROP_DISABLE_NAVIGATION_TOGGLE`] properties are passed on when they are set,
/// and the [`class`](retrace_dioxus::PROP_CLASS) is the `wa-page`'s, after its own,
/// `retrace-page`, which the crate's stylesheet styles.  With a
/// [`PAGE_PROP_MAX_WIDTH`], the page is no wider than that, and centered in the space
/// it's offered when that is wider.
///
/// A `<wa-page>` is made to be a whole HTML page, scrolled by the document; a window of
/// an app doesn't scroll.  So the page layout fills the space it's offered, like an
/// app's window, and scrolls its content itself, so that its banner, header, and
/// subheader stick to its top.
pub fn render_page_layout(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-page {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-page"), element.prop(retrace_dioxus::PROP_CLASS)])),
            "style": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("max-width: "), retrace_dioxus::css_length(&element.prop(PAGE_PROP_MAX_WIDTH)), retrace_core::PropValue::from(";")])),
            "mobile-breakpoint": retrace_dioxus::attribute(element.prop(PAGE_PROP_MOBILE_BREAKPOINT)),
            "navigation-placement": retrace_dioxus::attribute(element.prop(PAGE_PROP_NAVIGATION_PLACEMENT)),
            "disable-sticky": retrace_dioxus::attribute(element.prop(PAGE_PROP_DISABLE_STICKY)),
            "disable-navigation-toggle": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(PAGE_PROP_DISABLE_NAVIGATION_TOGGLE)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            if !element.slot(PAGE_SLOT_BANNER).is_empty() {
                div {
                    "slot": "banner",
                    {element.slot(PAGE_SLOT_BANNER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_HEADER).is_empty() {
                div {
                    "slot": "header",
                    {element.slot(PAGE_SLOT_HEADER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_SUBHEADER).is_empty() {
                div {
                    "slot": "subheader",
                    {element.slot(PAGE_SLOT_SUBHEADER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_MENU).is_empty() {
                div {
                    "slot": "menu",
                    {element.slot(PAGE_SLOT_MENU).render()}
                }
            }
            if !element.slot(PAGE_SLOT_NAVIGATION_HEADER).is_empty() {
                div {
                    "slot": "navigation-header",
                    {element.slot(PAGE_SLOT_NAVIGATION_HEADER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_NAVIGATION).is_empty() {
                div {
                    "slot": "navigation",
                    {element.slot(PAGE_SLOT_NAVIGATION).render()}
                }
            }
            if !element.slot(PAGE_SLOT_NAVIGATION_FOOTER).is_empty() {
                div {
                    "slot": "navigation-footer",
                    {element.slot(PAGE_SLOT_NAVIGATION_FOOTER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_NAVIGATION_TOGGLE).is_empty() {
                div {
                    "slot": "navigation-toggle",
                    {element.slot(PAGE_SLOT_NAVIGATION_TOGGLE).render()}
                }
            }
            if !element.slot(PAGE_SLOT_NAVIGATION_TOGGLE_ICON).is_empty() {
                div {
                    "slot": "navigation-toggle-icon",
                    {element.slot(PAGE_SLOT_NAVIGATION_TOGGLE_ICON).render()}
                }
            }
            if !element.slot(PAGE_SLOT_MAIN_HEADER).is_empty() {
                div {
                    "slot": "main-header",
                    {element.slot(PAGE_SLOT_MAIN_HEADER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_MAIN_FOOTER).is_empty() {
                div {
                    "slot": "main-footer",
                    {element.slot(PAGE_SLOT_MAIN_FOOTER).render()}
                }
            }
            if !element.slot(PAGE_SLOT_ASIDE).is_empty() {
                div {
                    "slot": "aside",
                    {element.slot(PAGE_SLOT_ASIDE).render()}
                }
            }
            if !element.slot(PAGE_SLOT_SKIP_TO_CONTENT).is_empty() {
                div {
                    "slot": "skip-to-content",
                    {element.slot(PAGE_SLOT_SKIP_TO_CONTENT).render()}
                }
            }
            if !element.slot(PAGE_SLOT_FOOTER).is_empty() {
                div {
                    "slot": "footer",
                    {element.slot(PAGE_SLOT_FOOTER).render()}
                }
            }
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`PAGE_STYLES`], with `registration`, and install
/// what it is made of: `page`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "page");
    for style in PAGE_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_page_layout),
        );
    }
}
