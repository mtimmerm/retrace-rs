//! Accordions: [`<wa-accordion>`](https://webawesome.com/docs/components/accordion).
//!
//! Generated from the widget mapping `accordion.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander+` style `accordion`.
pub const EXPANDER_GROUP_STYLE_ACCORDION: &str = "accordion";

/// Every style that the widget is registered for.
pub const ACCORDION_STYLES: [&str; 1] = [EXPANDER_GROUP_STYLE_ACCORDION];

/// The property for an accordion's appearance, which its items have: one of Web
/// Awesome's, `filled`, `outlined` (the default), `filled-outlined`, or `plain`.
pub const ACCORDION_PROP_APPEARANCE: &str = "appearance";

/// The property for where the icon that shows whether an accordion's items are
/// expanded is: `start` or `end` (the default) of their headings.
pub const ACCORDION_PROP_ICON_PLACEMENT: &str = "iconPlacement";

/// The property for the level of the headings of an accordion's items, from 1 to 6
/// (3 is the default), or `none` for no heading elements.
pub const ACCORDION_PROP_HEADING_LEVEL: &str = "headingLevel";

/// Renders an expander group as a `<wa-accordion>`: a vertical stack of sections, each
/// with a heading that expands and collapses it.  The group's expanders, in its main
/// slot, are the sections: [`<wa-accordion-item>`](crate::render_accordion_item)s, in the same
/// style.  The group's label, icon, and description slots aren't shown.
///
/// The [`ACCORDION_PROP_APPEARANCE`], [`ACCORDION_PROP_ICON_PLACEMENT`], and
/// [`ACCORDION_PROP_HEADING_LEVEL`] properties are passed on when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-accordion`'s.  The accordion lets
/// the user expand any number of its items: unless the group allows multiple
/// expansions, the group collapses the others when one is expanded.
pub fn render_accordion(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-accordion {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "appearance": retrace_dioxus::attribute(element.prop(ACCORDION_PROP_APPEARANCE)),
            "icon-placement": retrace_dioxus::attribute(element.prop(ACCORDION_PROP_ICON_PLACEMENT)),
            "heading-level": retrace_dioxus::attribute(element.prop(ACCORDION_PROP_HEADING_LEVEL)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`ACCORDION_STYLES`], with `registration`, and install
/// what it is made of: `accordion`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "accordion");
    for style in ACCORDION_STYLES {
        registration.register(
            retrace_core::IFACE_EXPANDER_GROUP,
            style,
            Arc::new(render_accordion),
        );
    }
}
