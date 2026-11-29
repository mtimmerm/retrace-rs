//! Progress bars: native `<progress>`es, in [Bulma's progress bar](https://bulma.io/documentation/elements/progress/) style.
//!
//! Generated from the widget mapping `progress.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `numberFormatter` style, after `progress-`, separated from the others by `-`.
pub const PROGRESS_COLORS: [&str; 10] = [
    "white", "light", "dark", "black", "text", "primary", "info", "success", "warning", "danger",
];

/// The `numberFormatter` style `progress`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS: &str = "progress";

/// The `numberFormatter` style `progress-white`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_WHITE: &str = "progress-white";

/// The `numberFormatter` style `progress-light`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_LIGHT: &str = "progress-light";

/// The `numberFormatter` style `progress-dark`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_DARK: &str = "progress-dark";

/// The `numberFormatter` style `progress-black`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_BLACK: &str = "progress-black";

/// The `numberFormatter` style `progress-text`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_TEXT: &str = "progress-text";

/// The `numberFormatter` style `progress-primary`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_PRIMARY: &str = "progress-primary";

/// The `numberFormatter` style `progress-info`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_INFO: &str = "progress-info";

/// The `numberFormatter` style `progress-success`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_SUCCESS: &str = "progress-success";

/// The `numberFormatter` style `progress-warning`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_WARNING: &str = "progress-warning";

/// The `numberFormatter` style `progress-danger`.
pub const NUMBER_FORMATTER_STYLE_PROGRESS_DANGER: &str = "progress-danger";

/// Every style that the widget is registered for.
pub const PROGRESS_STYLES: [&str; 11] = [
    NUMBER_FORMATTER_STYLE_PROGRESS,
    NUMBER_FORMATTER_STYLE_PROGRESS_WHITE,
    NUMBER_FORMATTER_STYLE_PROGRESS_LIGHT,
    NUMBER_FORMATTER_STYLE_PROGRESS_DARK,
    NUMBER_FORMATTER_STYLE_PROGRESS_BLACK,
    NUMBER_FORMATTER_STYLE_PROGRESS_TEXT,
    NUMBER_FORMATTER_STYLE_PROGRESS_PRIMARY,
    NUMBER_FORMATTER_STYLE_PROGRESS_INFO,
    NUMBER_FORMATTER_STYLE_PROGRESS_SUCCESS,
    NUMBER_FORMATTER_STYLE_PROGRESS_WARNING,
    NUMBER_FORMATTER_STYLE_PROGRESS_DANGER,
];

/// The property `value` of a `numberFormatter` widget, passed on to the `value` attribute.
pub const PROGRESS_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property for the value of a full progress bar: 100 by default.
pub const PROGRESS_PROP_MAX: &str = "max";

/// The property for a progress bar's size: `small`, `normal` (the default),
/// `medium`, or `large`.
pub const PROGRESS_PROP_SIZE: &str = "size";

/// Renders a number formatter as Bulma's `progress` bar: a native `<progress>`, filled
/// in proportion to its element's value, out of its [`max`](PROGRESS_PROP_MAX), 100 by
/// default.  Without a value, it shows that progress is being made, but not how much.
/// The style is `progress`, in Bulma's default color, or `progress` and a color, separated
/// by a hyphen, as in `progress-primary` ([`NUMBER_FORMATTER_STYLE_PROGRESS_PRIMARY`]): see
/// [`PROGRESS_STYLES`].
///
/// The bar's text, which a browser that can't draw it shows, is the value, as a
/// percentage.  The [`PROGRESS_PROP_SIZE`] property is Bulma's class for it, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<progress>`'s.
pub fn render_progress(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let colors = match style {
        "progress-white" => "is-white",
        "progress-light" => "is-light",
        "progress-dark" => "is-dark",
        "progress-black" => "is-black",
        "progress-text" => "is-text",
        "progress-primary" => "is-primary",
        "progress-info" => "is-info",
        "progress-success" => "is-success",
        "progress-warning" => "is-warning",
        "progress-danger" => "is-danger",
        _ => "",
    };
    rsx! {
        progress {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("progress"), retrace_core::PropValue::from(colors), match retrace_dioxus::text_of(&element.prop(PROGRESS_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "value": retrace_dioxus::attribute(element.prop(PROGRESS_PROP_VALUE)),
            "max": retrace_dioxus::attribute(retrace_dioxus::first_truthy([element.prop(PROGRESS_PROP_MAX), retrace_core::PropValue::from(100.0_f64)])),
            {retrace_dioxus::text_of(&element.prop(PROGRESS_PROP_VALUE)).unwrap_or_default()}
        }
    }
}

/// Register the widget for each style in [`PROGRESS_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/progress.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/progress.scss");
    for style in PROGRESS_STYLES {
        registration.register(
            retrace_core::IFACE_NUMBER_FORMATTER,
            style,
            Arc::new(render_progress),
        );
    }
}
