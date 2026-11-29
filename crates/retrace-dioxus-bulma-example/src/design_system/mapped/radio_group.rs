//! Radio groups: native radio buttons, in [Bulma's radio](https://bulma.io/documentation/form/radio/) style.
//!
//! Generated from the widget mapping `radio_group.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection+` style `radio`.
pub const SELECTION_GROUP_STYLE_RADIO: &str = "radio";

/// Every style that the widget is registered for.
pub const RADIO_GROUP_STYLES: [&str; 1] = [SELECTION_GROUP_STYLE_RADIO];

/// The property for whether a group's radio buttons are in a column: a Boolean.
pub const RADIO_GROUP_PROP_VERTICAL: &str = "vertical";

/// Renders a selection group as a Bulma field of [radio buttons](crate::design_system::render_radio),
/// its options, in the same style, of which the user picks one: the `radio` style
/// ([`SELECTION_GROUP_STYLE_RADIO`]).  The radio buttons share a name that the group
/// provides, so that checking one unchecks the others, and the arrow keys move between
/// them.
///
/// The element's label slot is the field's label, above the radio buttons, which are in
/// a row, or in a column while the [`vertical`](RADIO_GROUP_PROP_VERTICAL) property is
/// set.  Its icon and description slots aren't shown.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the field's.
pub fn render_radio_group(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::provide_values(&[(
        "group",
        retrace_dioxus::concat(&[
            retrace_core::PropValue::from("retrace-"),
            retrace_core::PropValue::from(f64::from(element.id())),
        ]),
    )]);
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("field"), element.prop(retrace_dioxus::PROP_CLASS)])),
            "role": "radiogroup",
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                p {
                    "class": "label",
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            div {
                "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("control"), retrace_core::PropValue::from("radios"), if retrace_dioxus::truthy(&element.prop(RADIO_GROUP_PROP_VERTICAL)) { retrace_core::PropValue::from("retrace-vertical") } else { retrace_core::PropValue::Null }])),
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`RADIO_GROUP_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/checkbox-radio.scss`, `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/checkbox-radio.scss");
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in RADIO_GROUP_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION_GROUP,
            style,
            Arc::new(render_radio_group),
        );
    }
}
