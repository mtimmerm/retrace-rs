//! Callouts: [`<wa-callout>`](https://webawesome.com/docs/components/callout)s.
//!
//! Generated from the widget mapping `callout.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `container` style, after `callout-`, separated from the others by `-`.
pub const CALLOUT_VARIANTS: [&str; 5] = ["neutral", "brand", "success", "warning", "danger"];

/// The values of the second part of a `container` style, after `callout-`, separated from the others by `-`.
pub const CALLOUT_SIZES: [&str; 5] = ["xs", "s", "m", "l", "xl"];

/// The `container` style `callout-neutral-xs`.
pub const CONTAINER_STYLE_CALLOUT_NEUTRAL_XS: &str = "callout-neutral-xs";

/// The `container` style `callout-neutral-s`.
pub const CONTAINER_STYLE_CALLOUT_NEUTRAL_S: &str = "callout-neutral-s";

/// The `container` style `callout-neutral-m`.
pub const CONTAINER_STYLE_CALLOUT_NEUTRAL_M: &str = "callout-neutral-m";

/// The `container` style `callout-neutral-l`.
pub const CONTAINER_STYLE_CALLOUT_NEUTRAL_L: &str = "callout-neutral-l";

/// The `container` style `callout-neutral-xl`.
pub const CONTAINER_STYLE_CALLOUT_NEUTRAL_XL: &str = "callout-neutral-xl";

/// The `container` style `callout-brand-xs`.
pub const CONTAINER_STYLE_CALLOUT_BRAND_XS: &str = "callout-brand-xs";

/// The `container` style `callout-brand-s`.
pub const CONTAINER_STYLE_CALLOUT_BRAND_S: &str = "callout-brand-s";

/// The `container` style `callout-brand-m`.
pub const CONTAINER_STYLE_CALLOUT_BRAND_M: &str = "callout-brand-m";

/// The `container` style `callout-brand-l`.
pub const CONTAINER_STYLE_CALLOUT_BRAND_L: &str = "callout-brand-l";

/// The `container` style `callout-brand-xl`.
pub const CONTAINER_STYLE_CALLOUT_BRAND_XL: &str = "callout-brand-xl";

/// The `container` style `callout-success-xs`.
pub const CONTAINER_STYLE_CALLOUT_SUCCESS_XS: &str = "callout-success-xs";

/// The `container` style `callout-success-s`.
pub const CONTAINER_STYLE_CALLOUT_SUCCESS_S: &str = "callout-success-s";

/// The `container` style `callout-success-m`.
pub const CONTAINER_STYLE_CALLOUT_SUCCESS_M: &str = "callout-success-m";

/// The `container` style `callout-success-l`.
pub const CONTAINER_STYLE_CALLOUT_SUCCESS_L: &str = "callout-success-l";

/// The `container` style `callout-success-xl`.
pub const CONTAINER_STYLE_CALLOUT_SUCCESS_XL: &str = "callout-success-xl";

/// The `container` style `callout-warning-xs`.
pub const CONTAINER_STYLE_CALLOUT_WARNING_XS: &str = "callout-warning-xs";

/// The `container` style `callout-warning-s`.
pub const CONTAINER_STYLE_CALLOUT_WARNING_S: &str = "callout-warning-s";

/// The `container` style `callout-warning-m`.
pub const CONTAINER_STYLE_CALLOUT_WARNING_M: &str = "callout-warning-m";

/// The `container` style `callout-warning-l`.
pub const CONTAINER_STYLE_CALLOUT_WARNING_L: &str = "callout-warning-l";

/// The `container` style `callout-warning-xl`.
pub const CONTAINER_STYLE_CALLOUT_WARNING_XL: &str = "callout-warning-xl";

/// The `container` style `callout-danger-xs`.
pub const CONTAINER_STYLE_CALLOUT_DANGER_XS: &str = "callout-danger-xs";

/// The `container` style `callout-danger-s`.
pub const CONTAINER_STYLE_CALLOUT_DANGER_S: &str = "callout-danger-s";

/// The `container` style `callout-danger-m`.
pub const CONTAINER_STYLE_CALLOUT_DANGER_M: &str = "callout-danger-m";

/// The `container` style `callout-danger-l`.
pub const CONTAINER_STYLE_CALLOUT_DANGER_L: &str = "callout-danger-l";

/// The `container` style `callout-danger-xl`.
pub const CONTAINER_STYLE_CALLOUT_DANGER_XL: &str = "callout-danger-xl";

/// Every style that the widget is registered for.
pub const CALLOUT_STYLES: [&str; 25] = [
    CONTAINER_STYLE_CALLOUT_NEUTRAL_XS,
    CONTAINER_STYLE_CALLOUT_NEUTRAL_S,
    CONTAINER_STYLE_CALLOUT_NEUTRAL_M,
    CONTAINER_STYLE_CALLOUT_NEUTRAL_L,
    CONTAINER_STYLE_CALLOUT_NEUTRAL_XL,
    CONTAINER_STYLE_CALLOUT_BRAND_XS,
    CONTAINER_STYLE_CALLOUT_BRAND_S,
    CONTAINER_STYLE_CALLOUT_BRAND_M,
    CONTAINER_STYLE_CALLOUT_BRAND_L,
    CONTAINER_STYLE_CALLOUT_BRAND_XL,
    CONTAINER_STYLE_CALLOUT_SUCCESS_XS,
    CONTAINER_STYLE_CALLOUT_SUCCESS_S,
    CONTAINER_STYLE_CALLOUT_SUCCESS_M,
    CONTAINER_STYLE_CALLOUT_SUCCESS_L,
    CONTAINER_STYLE_CALLOUT_SUCCESS_XL,
    CONTAINER_STYLE_CALLOUT_WARNING_XS,
    CONTAINER_STYLE_CALLOUT_WARNING_S,
    CONTAINER_STYLE_CALLOUT_WARNING_M,
    CONTAINER_STYLE_CALLOUT_WARNING_L,
    CONTAINER_STYLE_CALLOUT_WARNING_XL,
    CONTAINER_STYLE_CALLOUT_DANGER_XS,
    CONTAINER_STYLE_CALLOUT_DANGER_S,
    CONTAINER_STYLE_CALLOUT_DANGER_M,
    CONTAINER_STYLE_CALLOUT_DANGER_L,
    CONTAINER_STYLE_CALLOUT_DANGER_XL,
];

/// The property for a callout's appearance: one of Web Awesome's, `accent`,
/// `filled`, `outlined`, `filled-outlined` (the default), or `plain`.
pub const CALLOUT_PROP_APPEARANCE: &str = "appearance";

/// Slot: the callout's message, `<wa-callout>`'s default slot.
pub const CALLOUT_SLOT_MAIN: &str = retrace_core::SLOT_MAIN;

/// Slot: an icon, shown before the message, like a `<wa-icon>`.
pub const CALLOUT_SLOT_ICON: &str = "icon";

/// The slots of the widget besides its main content, in the order they are listed in its
/// mapping.
pub const CALLOUT_SLOTS: [&str; 1] = [CALLOUT_SLOT_ICON];

/// Renders a callout as a `<wa-callout>`: an important message, like a tip, a warning,
/// or an error, shown inline with the content around it.
///
/// The style is `callout`, then the callout's variant and size, separated by hyphens, as
/// in `callout-warning-m` ([`CONTAINER_STYLE_CALLOUT_WARNING_M`]): see
/// [`CALLOUT_STYLES`].  The element's main slot is the callout's message, and its
/// [`CALLOUT_SLOT_ICON`] slot is the icon before it, which is only shown when it has
/// content.  Its [`CALLOUT_PROP_APPEARANCE`] property is passed on when it is set, and
/// its [`class`](retrace_dioxus::PROP_CLASS) is the `wa-callout`'s.
pub fn render_callout(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let (variants, sizes) = match style {
        "callout-neutral-xs" => ("neutral", "xs"),
        "callout-neutral-s" => ("neutral", "s"),
        "callout-neutral-m" => ("neutral", "m"),
        "callout-neutral-l" => ("neutral", "l"),
        "callout-neutral-xl" => ("neutral", "xl"),
        "callout-brand-xs" => ("brand", "xs"),
        "callout-brand-s" => ("brand", "s"),
        "callout-brand-m" => ("brand", "m"),
        "callout-brand-l" => ("brand", "l"),
        "callout-brand-xl" => ("brand", "xl"),
        "callout-success-xs" => ("success", "xs"),
        "callout-success-s" => ("success", "s"),
        "callout-success-m" => ("success", "m"),
        "callout-success-l" => ("success", "l"),
        "callout-success-xl" => ("success", "xl"),
        "callout-warning-xs" => ("warning", "xs"),
        "callout-warning-s" => ("warning", "s"),
        "callout-warning-m" => ("warning", "m"),
        "callout-warning-l" => ("warning", "l"),
        "callout-warning-xl" => ("warning", "xl"),
        "callout-danger-xs" => ("danger", "xs"),
        "callout-danger-s" => ("danger", "s"),
        "callout-danger-m" => ("danger", "m"),
        "callout-danger-l" => ("danger", "l"),
        "callout-danger-xl" => ("danger", "xl"),
        _ => ("", ""),
    };
    rsx! {
        wa-callout {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "variant": retrace_dioxus::attribute(retrace_core::PropValue::from(variants)),
            "size": retrace_dioxus::attribute(retrace_core::PropValue::from(sizes)),
            "appearance": retrace_dioxus::attribute(element.prop(CALLOUT_PROP_APPEARANCE)),
            if !element.slot(CALLOUT_SLOT_ICON).is_empty() {
                span {
                    "slot": "icon",
                    {element.slot(CALLOUT_SLOT_ICON).render()}
                }
            }
            {element.slot(CALLOUT_SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`CALLOUT_STYLES`], with `registration`, and install
/// what it is made of: `callout`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "callout");
    for style in CALLOUT_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_callout),
        );
    }
}
