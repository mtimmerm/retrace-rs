//! Footers: [Bulma's footer](https://bulma.io/documentation/layout/footer/)s.
//!
//! Generated from the widget mapping `footer.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `footer`.
pub const CONTAINER_STYLE_FOOTER: &str = "footer";

/// Every style that the widget is registered for.
pub const FOOTER_STYLES: [&str; 1] = [CONTAINER_STYLE_FOOTER];

/// Renders a container as Bulma's `footer`: a `<footer>`, on a background, with
/// generous padding, for the end of a page: the `footer` style
/// ([`CONTAINER_STYLE_FOOTER`]).  The [`class`](retrace_dioxus::PROP_CLASS) is the
/// `<footer>`'s.
pub fn render_footer(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        footer {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("footer"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`FOOTER_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/footer.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/footer.scss");
    for style in FOOTER_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_footer),
        );
    }
}
