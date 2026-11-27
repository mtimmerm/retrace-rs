//! Segmented selection groups: [`<wa-radio-group>`](https://webawesome.com/docs/components/radio-group)s
//! of buttons.
//!
//! Generated from the widget mapping `segmented_group.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection+` style `segmented`.
pub const SELECTION_GROUP_STYLE_SEGMENTED: &str = "segmented";

/// Every style that the widget is registered for.
pub const SEGMENTED_GROUP_STYLES: [&str; 1] = [SELECTION_GROUP_STYLE_SEGMENTED];

/// The property for the direction a segmented group's buttons are laid out in:
/// `vertical` (the default) or `horizontal`.
pub const SEGMENTED_GROUP_PROP_ORIENTATION: &str = "orientation";

/// The property for the size of a segmented group's buttons: `xs`, `s`, `m` (the
/// default), `l`, or `xl`.
pub const SEGMENTED_GROUP_PROP_SIZE: &str = "size";

/// Renders a selection group as a `<wa-radio-group>` of buttons joined together, of which
/// the user picks one: the `segmented` style ([`SELECTION_GROUP_STYLE_SEGMENTED`]).  The
/// group's options, in its main slot, are [`<wa-radio>`](crate::render_segmented)
/// buttons, in the same style.
///
/// The element's label slot is the group's label.  Its icon and description slots aren't
/// shown.  The [`SEGMENTED_GROUP_PROP_ORIENTATION`] and [`SEGMENTED_GROUP_PROP_SIZE`]
/// properties are passed on when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-radio-group`'s.  The group checks the
/// option that the application selects, and the crate's script keeps the radio group's
/// own value that option's; the options report the user's changes.
pub fn render_segmented_group(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-radio-group {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "orientation": retrace_dioxus::attribute(element.prop(SEGMENTED_GROUP_PROP_ORIENTATION)),
            "size": retrace_dioxus::attribute(element.prop(SEGMENTED_GROUP_PROP_SIZE)),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                span {
                    "slot": "label",
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SEGMENTED_GROUP_STYLES`], with `registration`, and install
/// what it is made of: `radio-group`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "radio-group");
    for style in SEGMENTED_GROUP_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION_GROUP,
            style,
            Arc::new(render_segmented_group),
        );
    }
}
