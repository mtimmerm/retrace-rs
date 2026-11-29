//! Buttons: native `<button>`s, which Web Awesome's native styles give the look of its
//! [`<wa-button>`](https://webawesome.com/docs/components/button).
//!
//! Generated from the widget mapping `button.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `button` style, separated from the others by `-`.
pub const BUTTON_VARIANTS: [&str; 5] = ["neutral", "brand", "success", "warning", "danger"];

/// The values of the second part of a `button` style, separated from the others by `-`.
pub const BUTTON_SIZES: [&str; 5] = ["xs", "s", "m", "l", "xl"];

/// The `button` style `neutral-xs`.
pub const BUTTON_STYLE_NEUTRAL_XS: &str = "neutral-xs";

/// The `button` style `neutral-s`.
pub const BUTTON_STYLE_NEUTRAL_S: &str = "neutral-s";

/// The `button` style `neutral-m`.
pub const BUTTON_STYLE_NEUTRAL_M: &str = "neutral-m";

/// The `button` style `neutral-l`.
pub const BUTTON_STYLE_NEUTRAL_L: &str = "neutral-l";

/// The `button` style `neutral-xl`.
pub const BUTTON_STYLE_NEUTRAL_XL: &str = "neutral-xl";

/// The `button` style `brand-xs`.
pub const BUTTON_STYLE_BRAND_XS: &str = "brand-xs";

/// The `button` style `brand-s`.
pub const BUTTON_STYLE_BRAND_S: &str = "brand-s";

/// The `button` style `brand-m`.
pub const BUTTON_STYLE_BRAND_M: &str = "brand-m";

/// The `button` style `brand-l`.
pub const BUTTON_STYLE_BRAND_L: &str = "brand-l";

/// The `button` style `brand-xl`.
pub const BUTTON_STYLE_BRAND_XL: &str = "brand-xl";

/// The `button` style `success-xs`.
pub const BUTTON_STYLE_SUCCESS_XS: &str = "success-xs";

/// The `button` style `success-s`.
pub const BUTTON_STYLE_SUCCESS_S: &str = "success-s";

/// The `button` style `success-m`.
pub const BUTTON_STYLE_SUCCESS_M: &str = "success-m";

/// The `button` style `success-l`.
pub const BUTTON_STYLE_SUCCESS_L: &str = "success-l";

/// The `button` style `success-xl`.
pub const BUTTON_STYLE_SUCCESS_XL: &str = "success-xl";

/// The `button` style `warning-xs`.
pub const BUTTON_STYLE_WARNING_XS: &str = "warning-xs";

/// The `button` style `warning-s`.
pub const BUTTON_STYLE_WARNING_S: &str = "warning-s";

/// The `button` style `warning-m`.
pub const BUTTON_STYLE_WARNING_M: &str = "warning-m";

/// The `button` style `warning-l`.
pub const BUTTON_STYLE_WARNING_L: &str = "warning-l";

/// The `button` style `warning-xl`.
pub const BUTTON_STYLE_WARNING_XL: &str = "warning-xl";

/// The `button` style `danger-xs`.
pub const BUTTON_STYLE_DANGER_XS: &str = "danger-xs";

/// The `button` style `danger-s`.
pub const BUTTON_STYLE_DANGER_S: &str = "danger-s";

/// The `button` style `danger-m`.
pub const BUTTON_STYLE_DANGER_M: &str = "danger-m";

/// The `button` style `danger-l`.
pub const BUTTON_STYLE_DANGER_L: &str = "danger-l";

/// The `button` style `danger-xl`.
pub const BUTTON_STYLE_DANGER_XL: &str = "danger-xl";

/// Every style that the widget is registered for.
pub const BUTTON_STYLES: [&str; 25] = [
    BUTTON_STYLE_NEUTRAL_XS,
    BUTTON_STYLE_NEUTRAL_S,
    BUTTON_STYLE_NEUTRAL_M,
    BUTTON_STYLE_NEUTRAL_L,
    BUTTON_STYLE_NEUTRAL_XL,
    BUTTON_STYLE_BRAND_XS,
    BUTTON_STYLE_BRAND_S,
    BUTTON_STYLE_BRAND_M,
    BUTTON_STYLE_BRAND_L,
    BUTTON_STYLE_BRAND_XL,
    BUTTON_STYLE_SUCCESS_XS,
    BUTTON_STYLE_SUCCESS_S,
    BUTTON_STYLE_SUCCESS_M,
    BUTTON_STYLE_SUCCESS_L,
    BUTTON_STYLE_SUCCESS_XL,
    BUTTON_STYLE_WARNING_XS,
    BUTTON_STYLE_WARNING_S,
    BUTTON_STYLE_WARNING_M,
    BUTTON_STYLE_WARNING_L,
    BUTTON_STYLE_WARNING_XL,
    BUTTON_STYLE_DANGER_XS,
    BUTTON_STYLE_DANGER_S,
    BUTTON_STYLE_DANGER_M,
    BUTTON_STYLE_DANGER_L,
    BUTTON_STYLE_DANGER_XL,
];

/// The property for a button's appearance: one of Web Awesome's, `accent` (the
/// default), `filled`, `outlined`, `filled-outlined`, or `plain`.
pub const BUTTON_PROP_APPEARANCE: &str = "appearance";

/// The property for whether a button has rounded ends: a Boolean.
pub const BUTTON_PROP_PILL: &str = "pill";

/// Renders a button as a native `<button>`, which Web Awesome's native styles give the
/// look of its `<wa-button>`.
///
/// The style is the button's variant and size, separated by a hyphen, as in `brand-m`
/// ([`BUTTON_STYLE_BRAND_M`]): see [`BUTTON_STYLES`].  The button shows its icon slot,
/// its label slot, and its badge slot, in that order.  Its variant, size,
/// [`appearance`](BUTTON_PROP_APPEARANCE), and [`pill`](BUTTON_PROP_PILL) are Web
/// Awesome's classes for them, after its own, `retrace-button`, which the crate's
/// stylesheet styles, and its [`class`](retrace_dioxus::PROP_CLASS) is the `<button>`'s
/// too.
///
/// The button is disabled when its element isn't enabled, or when the application
/// doesn't listen for its clicks.  It reports clicks, and the focus coming and going,
/// when the application listens for them, and takes the focus when the application asks
/// it to.
pub fn render_button(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let (variants, sizes) = match style {
        "neutral-xs" => ("neutral", "xs"),
        "neutral-s" => ("neutral", "s"),
        "neutral-m" => ("neutral", "m"),
        "neutral-l" => ("neutral", "l"),
        "neutral-xl" => ("neutral", "xl"),
        "brand-xs" => ("brand", "xs"),
        "brand-s" => ("brand", "s"),
        "brand-m" => ("brand", "m"),
        "brand-l" => ("brand", "l"),
        "brand-xl" => ("brand", "xl"),
        "success-xs" => ("success", "xs"),
        "success-s" => ("success", "s"),
        "success-m" => ("success", "m"),
        "success-l" => ("success", "l"),
        "success-xl" => ("success", "xl"),
        "warning-xs" => ("warning", "xs"),
        "warning-s" => ("warning", "s"),
        "warning-m" => ("warning", "m"),
        "warning-l" => ("warning", "l"),
        "warning-xl" => ("warning", "xl"),
        "danger-xs" => ("danger", "xs"),
        "danger-s" => ("danger", "s"),
        "danger-m" => ("danger", "m"),
        "danger-l" => ("danger", "l"),
        "danger-xl" => ("danger", "xl"),
        _ => ("", ""),
    };
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true)
        && element.listens_for(retrace_core::INPUT_CLICK);
    let on_click_when = enabled;
    let on_click = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        button {
            "data-retrace-id": "{element.id()}",
            "type": "button",
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-button"), retrace_dioxus::concat(&[retrace_core::PropValue::from("wa-"), retrace_core::PropValue::from(variants)]), retrace_dioxus::concat(&[retrace_core::PropValue::from("wa-size-"), retrace_core::PropValue::from(sizes)]), match retrace_dioxus::text_of(&element.prop(BUTTON_PROP_APPEARANCE)).as_deref() { Some("accent") => retrace_core::PropValue::from("wa-accent"), Some("filled") => retrace_core::PropValue::from("wa-filled"), Some("outlined") => retrace_core::PropValue::from("wa-outlined"), Some("filled-outlined") => retrace_core::PropValue::from("wa-filled wa-outlined"), Some("plain") => retrace_core::PropValue::from("wa-plain"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(BUTTON_PROP_PILL)) { retrace_core::PropValue::from("wa-pill") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "disabled": !enabled,
            onclick: move |event: MouseEvent| {
                if on_click_when && on_click.listens_for(retrace_core::INPUT_CLICK) {
                    event.stop_propagation();
                    on_click.send_event(retrace_core::INPUT_CLICK);
                }
            },
            onfocus: move |_: FocusEvent| {
                if on_focus.listens_for(retrace_core::INPUT_FOCUS) {
                    on_focus.send_event(retrace_core::INPUT_FOCUS);
                }
            },
            onblur: move |_: FocusEvent| {
                if on_blur.listens_for(retrace_core::INPUT_BLUR) {
                    on_blur.send_event(retrace_core::INPUT_BLUR);
                }
            },
            if !element.slot(retrace_core::SLOT_ICON).is_empty() {
                span {
                    {element.slot(retrace_core::SLOT_ICON).render()}
                }
            }
            {element.slot(retrace_core::SLOT_LABEL).render()}
            if !element.slot(retrace_core::SLOT_BADGE).is_empty() {
                span {
                    {element.slot(retrace_core::SLOT_BADGE).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`BUTTON_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in BUTTON_STYLES {
        registration.register(retrace_core::IFACE_BUTTON, style, Arc::new(render_button));
    }
}
