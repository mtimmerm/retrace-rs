//! Labels: [Bulma's label](https://bulma.io/documentation/form/general/)s, as for form controls.
//!
//! Generated from the widget mapping `label.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `label`.
pub const CONTAINER_STYLE_LABEL: &str = "label";

/// Every style that the widget is registered for.
pub const LABEL_STYLES: [&str; 1] = [CONTAINER_STYLE_LABEL];

/// The property for a label's size: `small`, `normal` (the default), `medium`, or
/// `large`.
pub const LABEL_PROP_SIZE: &str = "size";

/// Renders a container as an HTML `<label>`, with Bulma's `label` class, and its
/// content: the bold text that labels a form control, above it: the `label` style
/// ([`CONTAINER_STYLE_LABEL`]).  The design system's inputs have labels of their own;
/// this one is for labelling something else in the same way, like a group of controls.
///
/// The [`LABEL_PROP_SIZE`] property is Bulma's class for it, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<label>`'s.
pub fn render_label(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        label {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("label"), match retrace_dioxus::text_of(&element.prop(LABEL_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`LABEL_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in LABEL_STYLES {
        registration.register(retrace_core::IFACE_CONTAINER, style, Arc::new(render_label));
    }
}
