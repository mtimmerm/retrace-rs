//! Radio groups: native `<fieldset>`s of radio buttons, which Web Awesome's native styles
//! give the look of its [`<wa-radio-group>`](https://webawesome.com/docs/components/radio-group).
//!
//! Generated from the widget mapping `radio_group.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection+` style `radio`.
pub const SELECTION_GROUP_STYLE_RADIO: &str = "radio";

/// Every style that the widget is registered for.
pub const RADIO_GROUP_STYLES: [&str; 1] = [SELECTION_GROUP_STYLE_RADIO];

/// The property for the direction a radio group's options are laid out in:
/// `vertical` (the default) or `horizontal`.
pub const RADIO_GROUP_PROP_ORIENTATION: &str = "orientation";

/// The property for the size of a radio group's options: `xs`, `s`, `m` (the
/// default), `l`, or `xl`.
pub const RADIO_GROUP_PROP_SIZE: &str = "size";

/// Renders a selection group as a native `<fieldset>` of radio buttons, of which the user
/// picks one: the `radio` style ([`SELECTION_GROUP_STYLE_RADIO`]).  The group's options,
/// in its main slot, are [radio buttons](crate::render_radio), in the same style, which
/// share a name that the group provides, so that checking one unchecks the others, and
/// the arrow keys move between them.
///
/// The element's label slot is the group's `<legend>`, and the text of its description
/// slot is its `aria-description` (elements in the slot are left out).  Its icon slot
/// isn't shown.  The [`RADIO_GROUP_PROP_ORIENTATION`] and [`RADIO_GROUP_PROP_SIZE`]
/// properties are classes of the group's, and the [`class`](retrace_dioxus::PROP_CLASS)
/// is the `<fieldset>`'s.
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
        fieldset {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-radio-group"), retrace_dioxus::concat(&[retrace_core::PropValue::from("wa-size-"), retrace_dioxus::first_truthy([element.prop(RADIO_GROUP_PROP_SIZE), retrace_core::PropValue::from("m")])]), if retrace_dioxus::text_of(&element.prop(RADIO_GROUP_PROP_ORIENTATION)) == retrace_dioxus::text_of(&retrace_core::PropValue::from("horizontal")) { retrace_core::PropValue::from("retrace-horizontal") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "aria-description": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                legend {
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`RADIO_GROUP_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in RADIO_GROUP_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION_GROUP,
            style,
            Arc::new(render_radio_group),
        );
    }
}
