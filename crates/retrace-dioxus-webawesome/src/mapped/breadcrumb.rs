//! Breadcrumbs: [`<wa-breadcrumb>`](https://webawesome.com/docs/components/breadcrumb)s.
//!
//! Generated from the widget mapping `breadcrumb.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button+` style `breadcrumb`.
pub const BUTTON_GROUP_STYLE_BREADCRUMB: &str = "breadcrumb";

/// Every style that the widget is registered for.
pub const BREADCRUMB_STYLES: [&str; 1] = [BUTTON_GROUP_STYLE_BREADCRUMB];

/// Renders a button group as a `<wa-breadcrumb>`: a trail of the levels of a hierarchy,
/// like the folders of a path, that shows where the user is, and lets them go back up:
/// the `breadcrumb` style ([`BUTTON_GROUP_STYLE_BREADCRUMB`]).  The group's buttons, in
/// its main slot, are the trail's [items](crate::render_breadcrumb_item), in the same
/// style; Web Awesome puts a separator between them, and marks the last as the current
/// one.
///
/// The text of the element's label slot is the breadcrumb's label, which assistive
/// technologies announce, but which isn't shown: elements in the slot are left out.  Its
/// icon and description slots aren't shown.  The [`class`](retrace_dioxus::PROP_CLASS) is
/// the `wa-breadcrumb`'s.
pub fn render_breadcrumb(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-breadcrumb {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "label": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_LABEL)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`BREADCRUMB_STYLES`], with `registration`, and install
/// what it is made of: `breadcrumb`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "breadcrumb");
    for style in BREADCRUMB_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON_GROUP,
            style,
            Arc::new(render_breadcrumb),
        );
    }
}
