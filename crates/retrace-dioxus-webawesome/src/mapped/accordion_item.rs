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
pub const ACCORDION_ITEM_PROP_EXPANDED: &str = retrace::PROP_EXPANDED;

/// Renders an expander as a `<wa-accordion-item>`: a section of an
/// [accordion](crate::render_accordion), with a heading that expands and collapses it.  The
/// label slot is the heading, and the main slot is the content.  The description slot
/// isn't shown.
///
/// The item is expanded when its element's [`expanded`](retrace::PROP_EXPANDED)
/// property is `true`, and disabled when its element isn't enabled, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-accordion-item`'s.  The user's
/// expanding and collapsing it is reported when the application listens for it.  The
/// accordion reports that with events that Dioxus can't listen for, so the crate's
/// script makes the item's hidden check box report it, as a `change`.
pub fn render_accordion_item(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let enabled = element
        .prop(retrace::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_change = element.clone();
    rsx! {
        wa-accordion-item {
            "class": Some(element.classes("")).filter(|class| !class.is_empty()),
            "expanded": retrace_dioxus::flag_attribute(&element, ACCORDION_ITEM_PROP_EXPANDED),
            "disabled": !enabled,
            input {
                "type": "checkbox",
                "hidden": "true",
                "data-retrace-expanded": "",
                onchange: move |event: FormEvent| {
                    let checked = event.checked();
                    let value = retrace::PropValue::from(checked);
                    on_change.set_user_prop(ACCORDION_ITEM_PROP_EXPANDED, &value);
                    let input = if checked { retrace::INPUT_EXPAND } else { retrace::INPUT_COLLAPSE };
                    if on_change.listens_for(input) {
                        event.stop_propagation();
                        on_change.send_event(input);
                    }
                },
            }
            if !element.slot(retrace::SLOT_LABEL).is_empty() {
                span {
                    "slot": "label",
                    {element.slot(retrace::SLOT_LABEL).render()}
                }
            }
            {element.slot(retrace::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`ACCORDION_ITEM_STYLES`], with `registration`, and install
/// what it is made of: `accordion-item`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "accordion-item");
    for style in ACCORDION_ITEM_STYLES {
        registration.register(
            retrace::IFACE_EXPANDER,
            style,
            Arc::new(render_accordion_item),
        );
    }
}
