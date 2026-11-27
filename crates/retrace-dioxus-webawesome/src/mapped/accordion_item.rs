//! Accordion items: [`<wa-accordion-item>`](https://webawesome.com/docs/components/accordion-item).
//!
//! Generated from the widget mapping `accordion_item.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander` style `accordion`.
pub const EXPANDER_STYLE_ACCORDION: &str = "accordion";

/// Every style that the widget is registered for.
pub const ACCORDION_ITEM_STYLES: [&str; 1] = [EXPANDER_STYLE_ACCORDION];

/// The property `expanded` of a `expander` widget, passed on to the `expanded` attribute.
pub const ACCORDION_ITEM_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;

/// Renders an expander as a `<wa-accordion-item>`: a section of an
/// [accordion](crate::render_accordion), with a heading that expands and collapses it.  The
/// label slot is the heading, and the main slot is the content.  The description slot
/// isn't shown.
///
/// The item is expanded when its element's [`expanded`](retrace_core::PROP_EXPANDED)
/// property is `true`, and disabled when its element isn't enabled, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-accordion-item`'s.  The user's
/// expanding and collapsing it is reported when the application listens for it.  The
/// accordion reports that with events that Dioxus can't listen for, so the crate's
/// script reports it through the presenter's
/// [DOM event channel](retrace_dioxus::dom_events).
pub fn render_accordion_item(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    element.on_dom_event("expanded", |element, value| {
        let Some(checked) = value.as_bool() else {
            return;
        };
        let value = retrace_core::PropValue::from(checked);
        element.set_user_prop(ACCORDION_ITEM_PROP_EXPANDED, &value);
        let input = if checked {
            retrace_core::INPUT_EXPAND
        } else {
            retrace_core::INPUT_COLLAPSE
        };
        if element.listens_for(input) {
            element.send_event(input);
        }
    });
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    rsx! {
        wa-accordion-item {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "expanded": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(ACCORDION_ITEM_PROP_EXPANDED)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            "disabled": !enabled,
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

/// Register the widget for each style in [`ACCORDION_ITEM_STYLES`], with `registration`, and install
/// what it is made of: `accordion-item`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "accordion-item");
    for style in ACCORDION_ITEM_STYLES {
        registration.register(
            retrace_core::IFACE_EXPANDER,
            style,
            Arc::new(render_accordion_item),
        );
    }
}
