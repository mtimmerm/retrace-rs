//! Panels: [Bulma's panel](https://bulma.io/documentation/components/panel/)s.
//!
//! Generated from the widget mapping `panel.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button+` style `panel`.
pub const BUTTON_GROUP_STYLE_PANEL: &str = "panel";

/// Every style that the widget is registered for.
pub const PANEL_STYLES: [&str; 1] = [BUTTON_GROUP_STYLE_PANEL];

/// The property for a panel's color: one of Bulma's, as the buttons' are, like
/// `primary`.  Without one, the panel is in Bulma's default color.
pub const PANEL_PROP_COLOR: &str = "color";

/// Renders a button group as Bulma's `panel`: a box with a heading, the element's label
/// slot, above a list of [blocks](crate::design_system::render_panel_block), its
/// buttons, in the same style: the `panel` style ([`BUTTON_GROUP_STYLE_PANEL`]).  The
/// heading isn't shown when the label slot is empty; the icon and description slots
/// aren't shown.  The [`PANEL_PROP_COLOR`] property is Bulma's class for the heading's
/// color, and the [`class`](retrace_dioxus::PROP_CLASS) is the `<nav>`'s.
pub fn render_panel(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        nav {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("panel"), if retrace_dioxus::truthy(&element.prop(PANEL_PROP_COLOR)) { retrace_dioxus::concat(&[retrace_core::PropValue::from("is-"), element.prop(PANEL_PROP_COLOR)]) } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                p {
                    "class": "panel-heading",
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`PANEL_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/panel.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/panel.scss");
    for style in PANEL_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON_GROUP,
            style,
            Arc::new(render_panel),
        );
    }
}
