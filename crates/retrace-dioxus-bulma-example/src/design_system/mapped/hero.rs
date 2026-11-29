//! Heroes: [Bulma's hero](https://bulma.io/documentation/layout/hero/)es.
//!
//! Generated from the widget mapping `hero.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, after `hero-`, separated from the others by `-`.
pub const HERO_COLORS: [&str; 10] = [
    "white", "light", "dark", "black", "text", "primary", "info", "success", "warning", "danger",
];

/// The `container` style `hero`.
pub const CONTAINER_STYLE_HERO: &str = "hero";

/// The `container` style `hero-white`.
pub const CONTAINER_STYLE_HERO_WHITE: &str = "hero-white";

/// The `container` style `hero-light`.
pub const CONTAINER_STYLE_HERO_LIGHT: &str = "hero-light";

/// The `container` style `hero-dark`.
pub const CONTAINER_STYLE_HERO_DARK: &str = "hero-dark";

/// The `container` style `hero-black`.
pub const CONTAINER_STYLE_HERO_BLACK: &str = "hero-black";

/// The `container` style `hero-text`.
pub const CONTAINER_STYLE_HERO_TEXT: &str = "hero-text";

/// The `container` style `hero-primary`.
pub const CONTAINER_STYLE_HERO_PRIMARY: &str = "hero-primary";

/// The `container` style `hero-info`.
pub const CONTAINER_STYLE_HERO_INFO: &str = "hero-info";

/// The `container` style `hero-success`.
pub const CONTAINER_STYLE_HERO_SUCCESS: &str = "hero-success";

/// The `container` style `hero-warning`.
pub const CONTAINER_STYLE_HERO_WARNING: &str = "hero-warning";

/// The `container` style `hero-danger`.
pub const CONTAINER_STYLE_HERO_DANGER: &str = "hero-danger";

/// Every style that the widget is registered for.
pub const HERO_STYLES: [&str; 11] = [
    CONTAINER_STYLE_HERO,
    CONTAINER_STYLE_HERO_WHITE,
    CONTAINER_STYLE_HERO_LIGHT,
    CONTAINER_STYLE_HERO_DARK,
    CONTAINER_STYLE_HERO_BLACK,
    CONTAINER_STYLE_HERO_TEXT,
    CONTAINER_STYLE_HERO_PRIMARY,
    CONTAINER_STYLE_HERO_INFO,
    CONTAINER_STYLE_HERO_SUCCESS,
    CONTAINER_STYLE_HERO_WARNING,
    CONTAINER_STYLE_HERO_DANGER,
];

/// The property for a hero's height: `small`, `normal` (the default), `medium`,
/// `large`, `halfheight`, half the window's height, or `fullheight`, all of it.
pub const HERO_PROP_SIZE: &str = "size";

/// Slot: the hero's body: its title and subtitle, usually.
pub const HERO_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: the hero's head, at its top, like a navbar.
pub const HERO_SLOT_HEADER: &str = "header";

/// Slot: the hero's foot, at its bottom, like tabs.
pub const HERO_SLOT_FOOTER: &str = "footer";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const HERO_SLOTS: [&str; 2] = [HERO_SLOT_HEADER, HERO_SLOT_FOOTER];

/// Renders a container as Bulma's `hero`: a full-width banner, usually with a title and
/// a subtitle, in its main slot, with optional [header](HERO_SLOT_HEADER) and
/// [footer](HERO_SLOT_FOOTER) slots, above and below it.
/// The style is `hero`, in Bulma's default color, or `hero` and a color, separated
/// by a hyphen, as in `hero-primary` ([`CONTAINER_STYLE_HERO_PRIMARY`]): see
/// [`HERO_STYLES`].
///
/// The [`HERO_PROP_SIZE`] property is Bulma's class for it, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<section>`'s.
pub fn render_hero(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let colors = match style {
        "hero-white" => "is-white",
        "hero-light" => "is-light",
        "hero-dark" => "is-dark",
        "hero-black" => "is-black",
        "hero-text" => "is-text",
        "hero-primary" => "is-primary",
        "hero-info" => "is-info",
        "hero-success" => "is-success",
        "hero-warning" => "is-warning",
        "hero-danger" => "is-danger",
        _ => "",
    };
    rsx! {
        section {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("hero"), retrace_core::PropValue::from(colors), if retrace_dioxus::truthy(&element.prop(HERO_PROP_SIZE)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("is-"), element.prop(HERO_PROP_SIZE)]) } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(HERO_SLOT_HEADER).is_empty() {
                div {
                    "class": "hero-head",
                    {element.slot(HERO_SLOT_HEADER).render()}
                }
            }
            div {
                "class": "hero-body",
                {element.slot(HERO_SLOT_MAIN).render()}
            }
            if !element.slot(HERO_SLOT_FOOTER).is_empty() {
                div {
                    "class": "hero-foot",
                    {element.slot(HERO_SLOT_FOOTER).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`HERO_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/hero.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/hero.scss");
    for style in HERO_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_hero));
    }
}
