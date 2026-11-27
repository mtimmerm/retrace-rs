//! Spinners: [`<wa-spinner>`](https://webawesome.com/docs/components/spinner).
//!
//! Generated from the widget mapping `spinner.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `display` style `spinner`.
pub const DISPLAY_STYLE_SPINNER: &str = "spinner";

/// Every style that the widget is registered for.
pub const SPINNER_STYLES: [&str; 1] = [DISPLAY_STYLE_SPINNER];

/// Renders a spinner as a `<wa-spinner>`: an operation is in progress, for an unknown
/// time.  Its size is the font size, which the app's CSS can set through its
/// [`class`](retrace_dioxus::PROP_CLASS), which is the `wa-spinner`'s.
pub fn render_spinner(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-spinner {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
        }
    }
}

/// Register the widget for each style in [`SPINNER_STYLES`], with `registration`, and install
/// what it is made of: `spinner`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "spinner");
    for style in SPINNER_STYLES {
        registration.register(retrace_core::IFACE_DISPLAY, style, Arc::new(render_spinner));
    }
}
