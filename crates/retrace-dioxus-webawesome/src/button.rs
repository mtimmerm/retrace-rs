//! Buttons: [`<wa-button>`](https://webawesome.com/docs/components/button).
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use dioxus::prelude::*;
use retrace::{
    IFACE_BUTTON, INPUT_BLUR, INPUT_CLICK, INPUT_FOCUS, PROP_ENABLED, SLOT_BADGE, SLOT_ICON,
    SLOT_LABEL,
};
use retrace_dioxus::{DioxusAppRegistration, ElementRef, take_focus_on_request};

use crate::assets::install_component;

/// The button variants, which are the first part of a button's style: its color, and
/// what it means.
pub const BUTTON_VARIANTS: [&str; 5] = ["neutral", "brand", "success", "warning", "danger"];

/// The button sizes, which are the second part of a button's style.
pub const BUTTON_SIZES: [&str; 5] = ["xs", "s", "m", "l", "xl"];

/// Defines a constant for each button style, and [`BUTTON_STYLES`], all of them.
macro_rules! button_styles {
    ($($name:ident = $style:literal,)*) => {
        $(
            #[doc = concat!("The button style `", $style, "`.")]
            pub const $name: &str = $style;
        )*

        /// Every button style, as registered: each of the [`BUTTON_VARIANTS`] in each of
        /// the [`BUTTON_SIZES`].
        pub const BUTTON_STYLES: &[&str] = &[$($name),*];
    };
}

button_styles! {
    BUTTON_STYLE_NEUTRAL_XS = "neutral-xs",
    BUTTON_STYLE_NEUTRAL_S = "neutral-s",
    BUTTON_STYLE_NEUTRAL_M = "neutral-m",
    BUTTON_STYLE_NEUTRAL_L = "neutral-l",
    BUTTON_STYLE_NEUTRAL_XL = "neutral-xl",
    BUTTON_STYLE_BRAND_XS = "brand-xs",
    BUTTON_STYLE_BRAND_S = "brand-s",
    BUTTON_STYLE_BRAND_M = "brand-m",
    BUTTON_STYLE_BRAND_L = "brand-l",
    BUTTON_STYLE_BRAND_XL = "brand-xl",
    BUTTON_STYLE_SUCCESS_XS = "success-xs",
    BUTTON_STYLE_SUCCESS_S = "success-s",
    BUTTON_STYLE_SUCCESS_M = "success-m",
    BUTTON_STYLE_SUCCESS_L = "success-l",
    BUTTON_STYLE_SUCCESS_XL = "success-xl",
    BUTTON_STYLE_WARNING_XS = "warning-xs",
    BUTTON_STYLE_WARNING_S = "warning-s",
    BUTTON_STYLE_WARNING_M = "warning-m",
    BUTTON_STYLE_WARNING_L = "warning-l",
    BUTTON_STYLE_WARNING_XL = "warning-xl",
    BUTTON_STYLE_DANGER_XS = "danger-xs",
    BUTTON_STYLE_DANGER_S = "danger-s",
    BUTTON_STYLE_DANGER_M = "danger-m",
    BUTTON_STYLE_DANGER_L = "danger-l",
    BUTTON_STYLE_DANGER_XL = "danger-xl",
}

/// The property for a button's appearance: one of Web Awesome's, `accent` (the
/// default), `filled`, `outlined`, `filled-outlined`, or `plain`.
pub const PROP_APPEARANCE: &str = "appearance";

/// The property for whether a button has rounded ends: a Boolean.
pub const PROP_PILL: &str = "pill";

/// Renders a button as a `<wa-button>`.
///
/// The style is the button's variant and size, separated by a hyphen, as in `brand-m`
/// ([`BUTTON_STYLE_BRAND_M`]): see [`BUTTON_STYLES`].  The button's label slot is its
/// content, its icon slot is before the label (`wa-button`'s `start` slot), and its
/// badge slot is after it (the `end` slot).  Its [`appearance`](PROP_APPEARANCE) and
/// [`pill`](PROP_PILL) properties are passed on when they are set, and its
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-button`'s.
///
/// The button is disabled when its element isn't enabled, or when the application
/// doesn't listen for its clicks.  It reports clicks, and the focus coming and going,
/// when the application listens for them, and takes the focus when the application asks
/// it to.
pub fn render_button(_iface: &str, style: &str, element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    take_focus_on_request(&element);
    let (variant, size) = style.split_once('-').unwrap_or((style, "m"));
    let enabled =
        element.prop(PROP_ENABLED).as_bool().unwrap_or(true) && element.listens_for(INPUT_CLICK);
    let appearance = element.prop(PROP_APPEARANCE).as_str().map(str::to_owned);
    let pill = element.prop(PROP_PILL).as_bool().unwrap_or(false);
    let (icon, badge) = (element.slot(SLOT_ICON), element.slot(SLOT_BADGE));
    let class = Some(element.classes("")).filter(|class| !class.is_empty());
    // A boolean attribute is on whenever it is present, whatever its value.  Dioxus
    // knows HTML's own, like `disabled`, and sets or removes them for a `bool`.  A web
    // component's own, like `pill`, are left out when they are off.
    let on = |on: bool| on.then_some("");
    let (clicks, focuses, blurs) = (element.clone(), element.clone(), element.clone());
    rsx! {
        wa-button {
            class,
            "data-retrace-id": "{element.id()}",
            variant,
            size,
            appearance,
            pill: on(pill),
            disabled: !enabled,
            onclick: move |event: MouseEvent| {
                if enabled {
                    event.stop_propagation();
                    clicks.send_event(INPUT_CLICK);
                }
            },
            onfocus: move |_| {
                if focuses.listens_for(INPUT_FOCUS) {
                    focuses.send_event(INPUT_FOCUS);
                }
            },
            onblur: move |_| {
                if blurs.listens_for(INPUT_BLUR) {
                    blurs.send_event(INPUT_BLUR);
                }
            },
            // Web Awesome lays a button out differently when its `start` or `end` slot
            // has content, so they are only filled when there is something to put there.
            if !icon.is_empty() {
                span { slot: "start", {icon.render()} }
            }
            {element.slot(SLOT_LABEL).render()}
            if !badge.is_empty() {
                span { slot: "end", {badge.render()} }
            }
        }
    }
}

/// Register a button for every style in [`BUTTON_STYLES`], and install the module of
/// `<wa-button>`, which they are made of.
pub(crate) fn register(registration: &mut dyn DioxusAppRegistration) {
    install_component(registration, "button");
    for style in BUTTON_STYLES {
        registration.register(IFACE_BUTTON, style, Arc::new(render_button));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_styles_are_every_variant_in_every_size() {
        let matrix: Vec<String> = BUTTON_VARIANTS
            .iter()
            .flat_map(|variant| {
                BUTTON_SIZES
                    .iter()
                    .map(move |size| format!("{variant}-{size}"))
            })
            .collect();
        assert_eq!(BUTTON_STYLES, matrix);
        assert_eq!(BUTTON_STYLE_NEUTRAL_XS, "neutral-xs");
    }
}
