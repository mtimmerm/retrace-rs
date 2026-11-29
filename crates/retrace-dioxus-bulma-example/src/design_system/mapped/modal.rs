//! Modals: [Bulma's modal](https://bulma.io/documentation/components/modal/)s.
//!
//! Generated from the widget mapping `modal.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander` style `modal`.
pub const EXPANDER_STYLE_MODAL: &str = "modal";

/// Every style that the widget is registered for.
pub const MODAL_STYLES: [&str; 1] = [EXPANDER_STYLE_MODAL];

/// The property `expanded` of a `expander` widget, passed on to the `class` attribute.
pub const MODAL_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;

/// Renders an expander as Bulma's `modal`: its main slot's content, in front of the
/// window, over a dark background that hides everything else, shown while the element
/// is expanded: the `modal` style ([`EXPANDER_STYLE_MODAL`]).  The content is usually a
/// [box](crate::design_system::render_box_element), or a [card](crate::design_system::render_card).
///
/// Only the application opens and closes it: the modal has no button for the user to
/// close it with, and its label and description slots aren't shown.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the modal's.
pub fn render_modal(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("modal"), if retrace_dioxus::truthy(&element.prop(MODAL_PROP_EXPANDED)) { retrace_core::PropValue::from("is-active") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "role": "dialog",
            "aria-modal": "true",
            "aria-hidden": retrace_dioxus::attribute(if !retrace_dioxus::truthy(&element.prop(MODAL_PROP_EXPANDED)) { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
            div {
                "class": "modal-background",
            }
            div {
                "class": "modal-content",
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`MODAL_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/modal.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/modal.scss");
    for style in MODAL_STYLES {
        registration.register(retrace_core::IFACE_EXPANDER, style, Arc::new(render_modal));
    }
}
