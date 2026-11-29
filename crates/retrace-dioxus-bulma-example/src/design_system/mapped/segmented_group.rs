//! Segmented selection groups: [Bulma's buttons](https://bulma.io/documentation/elements/button/#list-of-buttons), joined together.
//!
//! Generated from the widget mapping `segmented_group.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection+` style `segmented`.
pub const SELECTION_GROUP_STYLE_SEGMENTED: &str = "segmented";

/// Every style that the widget is registered for.
pub const SEGMENTED_GROUP_STYLES: [&str; 1] = [SELECTION_GROUP_STYLE_SEGMENTED];

/// The property for the size of a segmented group's buttons: `small`, `normal` (the
/// default), `medium`, or `large`.
pub const SEGMENTED_GROUP_PROP_SIZE: &str = "size";

/// Renders a selection group as a row of Bulma buttons joined together (Bulma's
/// `buttons has-addons`), of which the user picks one, in a Bulma field: the
/// `segmented` style ([`SELECTION_GROUP_STYLE_SEGMENTED`]).  The group's options, in its
/// main slot, are [buttons](crate::design_system::render_segmented), in the same style.
///
/// The element's label slot is the field's label, above the buttons.  Its icon and
/// description slots aren't shown.  The [`SEGMENTED_GROUP_PROP_SIZE`] property is the
/// size of the group's buttons, and the [`class`](retrace_dioxus::PROP_CLASS) is the
/// field's.
pub fn render_segmented_group(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::provide_values(&[("size", element.prop(SEGMENTED_GROUP_PROP_SIZE))]);
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("field"), element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                p {
                    "class": "label",
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            div {
                "class": "buttons has-addons",
                "role": "group",
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`SEGMENTED_GROUP_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/button.scss`, `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/button.scss");
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in SEGMENTED_GROUP_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION_GROUP,
            style,
            Arc::new(render_segmented_group),
        );
    }
}
