//! Badges: [`<wa-badge>`](https://webawesome.com/docs/components/badge).
//!
//! Generated from the widget mapping `badge.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, after `badge-`, separated from the others by `-`.
pub const BADGE_VARIANTS: [&str; 5] = ["neutral", "brand", "success", "warning", "danger"];

/// The values of the second part of a `container` style, after `badge-`, separated from the others by `-`.
pub const BADGE_SIZES: [&str; 5] = ["xs", "s", "m", "l", "xl"];

/// The `container` style `badge-neutral-xs`.
pub const CONTAINER_STYLE_BADGE_NEUTRAL_XS: &str = "badge-neutral-xs";

/// The `container` style `badge-neutral-s`.
pub const CONTAINER_STYLE_BADGE_NEUTRAL_S: &str = "badge-neutral-s";

/// The `container` style `badge-neutral-m`.
pub const CONTAINER_STYLE_BADGE_NEUTRAL_M: &str = "badge-neutral-m";

/// The `container` style `badge-neutral-l`.
pub const CONTAINER_STYLE_BADGE_NEUTRAL_L: &str = "badge-neutral-l";

/// The `container` style `badge-neutral-xl`.
pub const CONTAINER_STYLE_BADGE_NEUTRAL_XL: &str = "badge-neutral-xl";

/// The `container` style `badge-brand-xs`.
pub const CONTAINER_STYLE_BADGE_BRAND_XS: &str = "badge-brand-xs";

/// The `container` style `badge-brand-s`.
pub const CONTAINER_STYLE_BADGE_BRAND_S: &str = "badge-brand-s";

/// The `container` style `badge-brand-m`.
pub const CONTAINER_STYLE_BADGE_BRAND_M: &str = "badge-brand-m";

/// The `container` style `badge-brand-l`.
pub const CONTAINER_STYLE_BADGE_BRAND_L: &str = "badge-brand-l";

/// The `container` style `badge-brand-xl`.
pub const CONTAINER_STYLE_BADGE_BRAND_XL: &str = "badge-brand-xl";

/// The `container` style `badge-success-xs`.
pub const CONTAINER_STYLE_BADGE_SUCCESS_XS: &str = "badge-success-xs";

/// The `container` style `badge-success-s`.
pub const CONTAINER_STYLE_BADGE_SUCCESS_S: &str = "badge-success-s";

/// The `container` style `badge-success-m`.
pub const CONTAINER_STYLE_BADGE_SUCCESS_M: &str = "badge-success-m";

/// The `container` style `badge-success-l`.
pub const CONTAINER_STYLE_BADGE_SUCCESS_L: &str = "badge-success-l";

/// The `container` style `badge-success-xl`.
pub const CONTAINER_STYLE_BADGE_SUCCESS_XL: &str = "badge-success-xl";

/// The `container` style `badge-warning-xs`.
pub const CONTAINER_STYLE_BADGE_WARNING_XS: &str = "badge-warning-xs";

/// The `container` style `badge-warning-s`.
pub const CONTAINER_STYLE_BADGE_WARNING_S: &str = "badge-warning-s";

/// The `container` style `badge-warning-m`.
pub const CONTAINER_STYLE_BADGE_WARNING_M: &str = "badge-warning-m";

/// The `container` style `badge-warning-l`.
pub const CONTAINER_STYLE_BADGE_WARNING_L: &str = "badge-warning-l";

/// The `container` style `badge-warning-xl`.
pub const CONTAINER_STYLE_BADGE_WARNING_XL: &str = "badge-warning-xl";

/// The `container` style `badge-danger-xs`.
pub const CONTAINER_STYLE_BADGE_DANGER_XS: &str = "badge-danger-xs";

/// The `container` style `badge-danger-s`.
pub const CONTAINER_STYLE_BADGE_DANGER_S: &str = "badge-danger-s";

/// The `container` style `badge-danger-m`.
pub const CONTAINER_STYLE_BADGE_DANGER_M: &str = "badge-danger-m";

/// The `container` style `badge-danger-l`.
pub const CONTAINER_STYLE_BADGE_DANGER_L: &str = "badge-danger-l";

/// The `container` style `badge-danger-xl`.
pub const CONTAINER_STYLE_BADGE_DANGER_XL: &str = "badge-danger-xl";

/// Every style that the widget is registered for.
pub const BADGE_STYLES: [&str; 25] = [
    CONTAINER_STYLE_BADGE_NEUTRAL_XS,
    CONTAINER_STYLE_BADGE_NEUTRAL_S,
    CONTAINER_STYLE_BADGE_NEUTRAL_M,
    CONTAINER_STYLE_BADGE_NEUTRAL_L,
    CONTAINER_STYLE_BADGE_NEUTRAL_XL,
    CONTAINER_STYLE_BADGE_BRAND_XS,
    CONTAINER_STYLE_BADGE_BRAND_S,
    CONTAINER_STYLE_BADGE_BRAND_M,
    CONTAINER_STYLE_BADGE_BRAND_L,
    CONTAINER_STYLE_BADGE_BRAND_XL,
    CONTAINER_STYLE_BADGE_SUCCESS_XS,
    CONTAINER_STYLE_BADGE_SUCCESS_S,
    CONTAINER_STYLE_BADGE_SUCCESS_M,
    CONTAINER_STYLE_BADGE_SUCCESS_L,
    CONTAINER_STYLE_BADGE_SUCCESS_XL,
    CONTAINER_STYLE_BADGE_WARNING_XS,
    CONTAINER_STYLE_BADGE_WARNING_S,
    CONTAINER_STYLE_BADGE_WARNING_M,
    CONTAINER_STYLE_BADGE_WARNING_L,
    CONTAINER_STYLE_BADGE_WARNING_XL,
    CONTAINER_STYLE_BADGE_DANGER_XS,
    CONTAINER_STYLE_BADGE_DANGER_S,
    CONTAINER_STYLE_BADGE_DANGER_M,
    CONTAINER_STYLE_BADGE_DANGER_L,
    CONTAINER_STYLE_BADGE_DANGER_XL,
];

/// The property for a badge's appearance: one of Web Awesome's, `accent` (the
/// default), `filled`, `outlined`, or `filled-outlined`.
pub const BADGE_PROP_APPEARANCE: &str = "appearance";

/// The property for whether a badge has rounded ends: a Boolean.
pub const BADGE_PROP_PILL: &str = "pill";

/// The property for an animation that draws attention to a badge: `none` (the
/// default), `pulse`, or `bounce`.
pub const BADGE_PROP_ATTENTION: &str = "attention";

/// Slot: the badge's content, `<wa-badge>`'s default slot.
pub const BADGE_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: something placed before the badge's content, like an icon.
pub const BADGE_SLOT_START: &str = "start";

/// Slot: something placed after the badge's content, like an icon.
pub const BADGE_SLOT_END: &str = "end";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const BADGE_SLOTS: [&str; 2] = [BADGE_SLOT_START, BADGE_SLOT_END];

/// Renders a badge as a `<wa-badge>`: a status, count, or label that draws attention to
/// the content beside it.
///
/// The style is `badge`, then the badge's variant and size, separated by hyphens, as in
/// `badge-brand-m` ([`CONTAINER_STYLE_BADGE_BRAND_M`]): see [`BADGE_STYLES`].  The size
/// is the badge's font size, Web Awesome's of that size.  The element's main slot is the
/// badge's content, its [`BADGE_SLOT_START`] slot is before the content, and its
/// [`BADGE_SLOT_END`] slot is after it: each is only filled when it has content.  Its
/// [`BADGE_PROP_APPEARANCE`], [`BADGE_PROP_PILL`], and [`BADGE_PROP_ATTENTION`]
/// properties are passed on when they are set, and its
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-badge`'s.
pub fn render_badge(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let (variants, sizes) = match style {
        "badge-neutral-xs" => ("neutral", "xs"),
        "badge-neutral-s" => ("neutral", "s"),
        "badge-neutral-m" => ("neutral", "m"),
        "badge-neutral-l" => ("neutral", "l"),
        "badge-neutral-xl" => ("neutral", "xl"),
        "badge-brand-xs" => ("brand", "xs"),
        "badge-brand-s" => ("brand", "s"),
        "badge-brand-m" => ("brand", "m"),
        "badge-brand-l" => ("brand", "l"),
        "badge-brand-xl" => ("brand", "xl"),
        "badge-success-xs" => ("success", "xs"),
        "badge-success-s" => ("success", "s"),
        "badge-success-m" => ("success", "m"),
        "badge-success-l" => ("success", "l"),
        "badge-success-xl" => ("success", "xl"),
        "badge-warning-xs" => ("warning", "xs"),
        "badge-warning-s" => ("warning", "s"),
        "badge-warning-m" => ("warning", "m"),
        "badge-warning-l" => ("warning", "l"),
        "badge-warning-xl" => ("warning", "xl"),
        "badge-danger-xs" => ("danger", "xs"),
        "badge-danger-s" => ("danger", "s"),
        "badge-danger-m" => ("danger", "m"),
        "badge-danger-l" => ("danger", "l"),
        "badge-danger-xl" => ("danger", "xl"),
        _ => ("", ""),
    };
    rsx! {
        wa-badge {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_dioxus::concat(&[retrace_core::PropValue::from("wa-size-"), retrace_core::PropValue::from(sizes)]), element.prop(retrace_dioxus::PROP_CLASS)])),
            "variant": retrace_dioxus::attribute(retrace_core::PropValue::from(variants)),
            "appearance": retrace_dioxus::attribute(element.prop(BADGE_PROP_APPEARANCE)),
            "pill": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(BADGE_PROP_PILL)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            "attention": retrace_dioxus::attribute(element.prop(BADGE_PROP_ATTENTION)),
            if !element.slot(BADGE_SLOT_START).is_empty() {
                span {
                    "slot": "start",
                    {element.slot(BADGE_SLOT_START).render()}
                }
            }
            {element.slot(BADGE_SLOT_MAIN).render()}
            if !element.slot(BADGE_SLOT_END).is_empty() {
                span {
                    "slot": "end",
                    {element.slot(BADGE_SLOT_END).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`BADGE_STYLES`], with `registration`, and install
/// what it is made of: `badge`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "badge");
    for style in BADGE_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_badge));
    }
}
