//! Sections: [Bulma's section](https://bulma.io/documentation/layout/section/)s.
//!
//! Generated from the widget mapping `section.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `section`.
pub const CONTAINER_STYLE_SECTION: &str = "section";

/// Every style that the widget is registered for.
pub const SECTION_STYLES: [&str; 1] = [CONTAINER_STYLE_SECTION];

/// The property for a section's padding: `normal` (the default), `medium`, or
/// `large`.
pub const SECTION_PROP_SIZE: &str = "size";

/// Renders a container as Bulma's `section`: a `<section>` that spaces its content from
/// the page's other sections, with padding: the `section` style
/// ([`CONTAINER_STYLE_SECTION`]).  The [`SECTION_PROP_SIZE`] property is Bulma's class
/// for it, and the [`class`](retrace_dioxus::PROP_CLASS) is the `<section>`'s.
pub fn render_section(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        section {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("section"), match retrace_dioxus::text_of(&element.prop(SECTION_PROP_SIZE)).as_deref() { Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SECTION_STYLES`], with `registration`, and install
/// what it is made of: `bulma/layout/section.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/layout/section.scss");
    for style in SECTION_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_section),
        );
    }
}
