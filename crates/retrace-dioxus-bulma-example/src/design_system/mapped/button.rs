//! Buttons: native `<button>`s, in [Bulma's button](https://bulma.io/documentation/elements/button/) style.
//!
//! Generated from the widget mapping `button.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `button` style, separated from the others by `-`.
pub const BUTTON_COLORS: [&str; 12] = [
    "default", "white", "light", "dark", "black", "text", "ghost", "primary", "info", "success",
    "warning", "danger",
];

/// The values of the second part of a `button` style, separated from the others by `-`.
pub const BUTTON_SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The `button` style `default-small`.
pub const BUTTON_STYLE_DEFAULT_SMALL: &str = "default-small";

/// The `button` style `default-normal`.
pub const BUTTON_STYLE_DEFAULT_NORMAL: &str = "default-normal";

/// The `button` style `default-medium`.
pub const BUTTON_STYLE_DEFAULT_MEDIUM: &str = "default-medium";

/// The `button` style `default-large`.
pub const BUTTON_STYLE_DEFAULT_LARGE: &str = "default-large";

/// The `button` style `white-small`.
pub const BUTTON_STYLE_WHITE_SMALL: &str = "white-small";

/// The `button` style `white-normal`.
pub const BUTTON_STYLE_WHITE_NORMAL: &str = "white-normal";

/// The `button` style `white-medium`.
pub const BUTTON_STYLE_WHITE_MEDIUM: &str = "white-medium";

/// The `button` style `white-large`.
pub const BUTTON_STYLE_WHITE_LARGE: &str = "white-large";

/// The `button` style `light-small`.
pub const BUTTON_STYLE_LIGHT_SMALL: &str = "light-small";

/// The `button` style `light-normal`.
pub const BUTTON_STYLE_LIGHT_NORMAL: &str = "light-normal";

/// The `button` style `light-medium`.
pub const BUTTON_STYLE_LIGHT_MEDIUM: &str = "light-medium";

/// The `button` style `light-large`.
pub const BUTTON_STYLE_LIGHT_LARGE: &str = "light-large";

/// The `button` style `dark-small`.
pub const BUTTON_STYLE_DARK_SMALL: &str = "dark-small";

/// The `button` style `dark-normal`.
pub const BUTTON_STYLE_DARK_NORMAL: &str = "dark-normal";

/// The `button` style `dark-medium`.
pub const BUTTON_STYLE_DARK_MEDIUM: &str = "dark-medium";

/// The `button` style `dark-large`.
pub const BUTTON_STYLE_DARK_LARGE: &str = "dark-large";

/// The `button` style `black-small`.
pub const BUTTON_STYLE_BLACK_SMALL: &str = "black-small";

/// The `button` style `black-normal`.
pub const BUTTON_STYLE_BLACK_NORMAL: &str = "black-normal";

/// The `button` style `black-medium`.
pub const BUTTON_STYLE_BLACK_MEDIUM: &str = "black-medium";

/// The `button` style `black-large`.
pub const BUTTON_STYLE_BLACK_LARGE: &str = "black-large";

/// The `button` style `text-small`.
pub const BUTTON_STYLE_TEXT_SMALL: &str = "text-small";

/// The `button` style `text-normal`.
pub const BUTTON_STYLE_TEXT_NORMAL: &str = "text-normal";

/// The `button` style `text-medium`.
pub const BUTTON_STYLE_TEXT_MEDIUM: &str = "text-medium";

/// The `button` style `text-large`.
pub const BUTTON_STYLE_TEXT_LARGE: &str = "text-large";

/// The `button` style `ghost-small`.
pub const BUTTON_STYLE_GHOST_SMALL: &str = "ghost-small";

/// The `button` style `ghost-normal`.
pub const BUTTON_STYLE_GHOST_NORMAL: &str = "ghost-normal";

/// The `button` style `ghost-medium`.
pub const BUTTON_STYLE_GHOST_MEDIUM: &str = "ghost-medium";

/// The `button` style `ghost-large`.
pub const BUTTON_STYLE_GHOST_LARGE: &str = "ghost-large";

/// The `button` style `primary-small`.
pub const BUTTON_STYLE_PRIMARY_SMALL: &str = "primary-small";

/// The `button` style `primary-normal`.
pub const BUTTON_STYLE_PRIMARY_NORMAL: &str = "primary-normal";

/// The `button` style `primary-medium`.
pub const BUTTON_STYLE_PRIMARY_MEDIUM: &str = "primary-medium";

/// The `button` style `primary-large`.
pub const BUTTON_STYLE_PRIMARY_LARGE: &str = "primary-large";

/// The `button` style `info-small`.
pub const BUTTON_STYLE_INFO_SMALL: &str = "info-small";

/// The `button` style `info-normal`.
pub const BUTTON_STYLE_INFO_NORMAL: &str = "info-normal";

/// The `button` style `info-medium`.
pub const BUTTON_STYLE_INFO_MEDIUM: &str = "info-medium";

/// The `button` style `info-large`.
pub const BUTTON_STYLE_INFO_LARGE: &str = "info-large";

/// The `button` style `success-small`.
pub const BUTTON_STYLE_SUCCESS_SMALL: &str = "success-small";

/// The `button` style `success-normal`.
pub const BUTTON_STYLE_SUCCESS_NORMAL: &str = "success-normal";

/// The `button` style `success-medium`.
pub const BUTTON_STYLE_SUCCESS_MEDIUM: &str = "success-medium";

/// The `button` style `success-large`.
pub const BUTTON_STYLE_SUCCESS_LARGE: &str = "success-large";

/// The `button` style `warning-small`.
pub const BUTTON_STYLE_WARNING_SMALL: &str = "warning-small";

/// The `button` style `warning-normal`.
pub const BUTTON_STYLE_WARNING_NORMAL: &str = "warning-normal";

/// The `button` style `warning-medium`.
pub const BUTTON_STYLE_WARNING_MEDIUM: &str = "warning-medium";

/// The `button` style `warning-large`.
pub const BUTTON_STYLE_WARNING_LARGE: &str = "warning-large";

/// The `button` style `danger-small`.
pub const BUTTON_STYLE_DANGER_SMALL: &str = "danger-small";

/// The `button` style `danger-normal`.
pub const BUTTON_STYLE_DANGER_NORMAL: &str = "danger-normal";

/// The `button` style `danger-medium`.
pub const BUTTON_STYLE_DANGER_MEDIUM: &str = "danger-medium";

/// The `button` style `danger-large`.
pub const BUTTON_STYLE_DANGER_LARGE: &str = "danger-large";

/// Every style that the widget is registered for.
pub const BUTTON_STYLES: [&str; 48] = [
    BUTTON_STYLE_DEFAULT_SMALL,
    BUTTON_STYLE_DEFAULT_NORMAL,
    BUTTON_STYLE_DEFAULT_MEDIUM,
    BUTTON_STYLE_DEFAULT_LARGE,
    BUTTON_STYLE_WHITE_SMALL,
    BUTTON_STYLE_WHITE_NORMAL,
    BUTTON_STYLE_WHITE_MEDIUM,
    BUTTON_STYLE_WHITE_LARGE,
    BUTTON_STYLE_LIGHT_SMALL,
    BUTTON_STYLE_LIGHT_NORMAL,
    BUTTON_STYLE_LIGHT_MEDIUM,
    BUTTON_STYLE_LIGHT_LARGE,
    BUTTON_STYLE_DARK_SMALL,
    BUTTON_STYLE_DARK_NORMAL,
    BUTTON_STYLE_DARK_MEDIUM,
    BUTTON_STYLE_DARK_LARGE,
    BUTTON_STYLE_BLACK_SMALL,
    BUTTON_STYLE_BLACK_NORMAL,
    BUTTON_STYLE_BLACK_MEDIUM,
    BUTTON_STYLE_BLACK_LARGE,
    BUTTON_STYLE_TEXT_SMALL,
    BUTTON_STYLE_TEXT_NORMAL,
    BUTTON_STYLE_TEXT_MEDIUM,
    BUTTON_STYLE_TEXT_LARGE,
    BUTTON_STYLE_GHOST_SMALL,
    BUTTON_STYLE_GHOST_NORMAL,
    BUTTON_STYLE_GHOST_MEDIUM,
    BUTTON_STYLE_GHOST_LARGE,
    BUTTON_STYLE_PRIMARY_SMALL,
    BUTTON_STYLE_PRIMARY_NORMAL,
    BUTTON_STYLE_PRIMARY_MEDIUM,
    BUTTON_STYLE_PRIMARY_LARGE,
    BUTTON_STYLE_INFO_SMALL,
    BUTTON_STYLE_INFO_NORMAL,
    BUTTON_STYLE_INFO_MEDIUM,
    BUTTON_STYLE_INFO_LARGE,
    BUTTON_STYLE_SUCCESS_SMALL,
    BUTTON_STYLE_SUCCESS_NORMAL,
    BUTTON_STYLE_SUCCESS_MEDIUM,
    BUTTON_STYLE_SUCCESS_LARGE,
    BUTTON_STYLE_WARNING_SMALL,
    BUTTON_STYLE_WARNING_NORMAL,
    BUTTON_STYLE_WARNING_MEDIUM,
    BUTTON_STYLE_WARNING_LARGE,
    BUTTON_STYLE_DANGER_SMALL,
    BUTTON_STYLE_DANGER_NORMAL,
    BUTTON_STYLE_DANGER_MEDIUM,
    BUTTON_STYLE_DANGER_LARGE,
];

/// The property for whether a button is outlined, rather than filled: a Boolean.
pub const BUTTON_PROP_OUTLINED: &str = "outlined";

/// The property for whether a button's text and background colors are swapped: a
/// Boolean.
pub const BUTTON_PROP_INVERTED: &str = "inverted";

/// The property for whether a button has rounded ends: a Boolean.
pub const BUTTON_PROP_ROUNDED: &str = "rounded";

/// The property for whether a button shows a spinner, instead of its content: a
/// Boolean.
pub const BUTTON_PROP_LOADING: &str = "loading";

/// The property for whether a button is as wide as its container: a Boolean.
pub const BUTTON_PROP_FULL_WIDTH: &str = "fullWidth";

/// Renders a button as a native `<button>`, with Bulma's `button` class.
///
/// The style is the button's color and size, separated by a hyphen, as in
/// `primary-normal` ([`BUTTON_STYLE_PRIMARY_NORMAL`]): see [`BUTTON_STYLES`].  The color
/// `default` is Bulma's button without a color, and the size `normal` is Bulma's
/// button without a size.  The button shows its icon slot, and then its label slot;
/// its badge slot isn't shown.  The
/// [`outlined`](BUTTON_PROP_OUTLINED), [`inverted`](BUTTON_PROP_INVERTED),
/// [`rounded`](BUTTON_PROP_ROUNDED), [`loading`](BUTTON_PROP_LOADING), and
/// [`fullWidth`](BUTTON_PROP_FULL_WIDTH) properties are Bulma's classes for them, and
/// the [`class`](retrace_dioxus::PROP_CLASS) is the `<button>`'s too.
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
    let (colors, sizes) = match style {
        "default-small" => ("", "is-small"),
        "default-normal" => ("", ""),
        "default-medium" => ("", "is-medium"),
        "default-large" => ("", "is-large"),
        "white-small" => ("is-white", "is-small"),
        "white-normal" => ("is-white", ""),
        "white-medium" => ("is-white", "is-medium"),
        "white-large" => ("is-white", "is-large"),
        "light-small" => ("is-light", "is-small"),
        "light-normal" => ("is-light", ""),
        "light-medium" => ("is-light", "is-medium"),
        "light-large" => ("is-light", "is-large"),
        "dark-small" => ("is-dark", "is-small"),
        "dark-normal" => ("is-dark", ""),
        "dark-medium" => ("is-dark", "is-medium"),
        "dark-large" => ("is-dark", "is-large"),
        "black-small" => ("is-black", "is-small"),
        "black-normal" => ("is-black", ""),
        "black-medium" => ("is-black", "is-medium"),
        "black-large" => ("is-black", "is-large"),
        "text-small" => ("is-text", "is-small"),
        "text-normal" => ("is-text", ""),
        "text-medium" => ("is-text", "is-medium"),
        "text-large" => ("is-text", "is-large"),
        "ghost-small" => ("is-ghost", "is-small"),
        "ghost-normal" => ("is-ghost", ""),
        "ghost-medium" => ("is-ghost", "is-medium"),
        "ghost-large" => ("is-ghost", "is-large"),
        "primary-small" => ("is-primary", "is-small"),
        "primary-normal" => ("is-primary", ""),
        "primary-medium" => ("is-primary", "is-medium"),
        "primary-large" => ("is-primary", "is-large"),
        "info-small" => ("is-info", "is-small"),
        "info-normal" => ("is-info", ""),
        "info-medium" => ("is-info", "is-medium"),
        "info-large" => ("is-info", "is-large"),
        "success-small" => ("is-success", "is-small"),
        "success-normal" => ("is-success", ""),
        "success-medium" => ("is-success", "is-medium"),
        "success-large" => ("is-success", "is-large"),
        "warning-small" => ("is-warning", "is-small"),
        "warning-normal" => ("is-warning", ""),
        "warning-medium" => ("is-warning", "is-medium"),
        "warning-large" => ("is-warning", "is-large"),
        "danger-small" => ("is-danger", "is-small"),
        "danger-normal" => ("is-danger", ""),
        "danger-medium" => ("is-danger", "is-medium"),
        "danger-large" => ("is-danger", "is-large"),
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
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("button"), retrace_core::PropValue::from(colors), retrace_core::PropValue::from(sizes), if retrace_dioxus::truthy(&element.prop(BUTTON_PROP_OUTLINED)) { retrace_core::PropValue::from("is-outlined") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(BUTTON_PROP_INVERTED)) { retrace_core::PropValue::from("is-inverted") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(BUTTON_PROP_ROUNDED)) { retrace_core::PropValue::from("is-rounded") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(BUTTON_PROP_LOADING)) { retrace_core::PropValue::from("is-loading") } else { retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(BUTTON_PROP_FULL_WIDTH)) { retrace_core::PropValue::from("is-fullwidth") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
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
            {element.slot(retrace_core::SLOT_ICON).render()}
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                span {
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`BUTTON_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/button.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/button.scss");
    for style in BUTTON_STYLES {
        registration.register(retrace_core::IFACE_BUTTON, style, Arc::new(render_button));
    }
}
