//! Details: [`<wa-details>`](https://webawesome.com/docs/components/details).
//!
//! Generated from the widget mapping `details.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander` style `details`.
pub const EXPANDER_STYLE_DETAILS: &str = "details";

/// Every style that the widget is registered for.
pub const DETAILS_STYLES: [&str; 1] = [EXPANDER_STYLE_DETAILS];

/// The property `expanded` of a `expander` widget, passed on to the `open` attribute.
pub const DETAILS_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;

/// The property for a details' appearance: one of Web Awesome's, `outlined` (the
/// default), `filled`, `filled-outlined`, or `plain`.
pub const DETAILS_PROP_APPEARANCE: &str = "appearance";

/// The property for where the icon that shows whether a details is expanded is:
/// `start` or `end` (the default) of its summary.
pub const DETAILS_PROP_ICON_PLACEMENT: &str = "iconPlacement";

/// Renders an expander as a `<wa-details>`: a summary that the user expands to show
/// the content under it, and collapses again: the `details` style
/// ([`EXPANDER_STYLE_DETAILS`]).
///
/// The element's label slot is the summary, and its main slot is the content.  Its
/// description slot isn't shown.  It is open when its element's
/// [`expanded`](retrace_core::PROP_EXPANDED) property is `true`, and disabled when its
/// element isn't enabled.  Its [`DETAILS_PROP_APPEARANCE`] and
/// [`DETAILS_PROP_ICON_PLACEMENT`] properties are passed on when they are set, and its
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-details`'s.
///
/// The user's expanding and collapsing it is reported when the application listens for
/// it: `<wa-details>` reports that, and the application's own changes, with events that
/// Dioxus can't listen for, so the crate's script reports the user's through the
/// presenter's [DOM event channel](retrace_dioxus::dom_events).  The widget marks the
/// `<wa-details>` with whether its element is expanded, so that the script can tell
/// them apart.
pub fn render_details(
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
        element.set_user_prop(DETAILS_PROP_EXPANDED, &value);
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
        wa-details {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "open": retrace_dioxus::truthy(&element.prop(DETAILS_PROP_EXPANDED)),
            "data-retrace-expanded": retrace_dioxus::truthy(&element.prop(DETAILS_PROP_EXPANDED)),
            "disabled": !enabled,
            "appearance": retrace_dioxus::attribute(element.prop(DETAILS_PROP_APPEARANCE)),
            "icon-placement": retrace_dioxus::attribute(element.prop(DETAILS_PROP_ICON_PLACEMENT)),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                span {
                    "slot": "summary",
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`DETAILS_STYLES`], with `registration`, and install
/// what it is made of: `details`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "details");
    for style in DETAILS_STYLES {
        registration.register(
            retrace_core::IFACE_EXPANDER,
            style,
            Arc::new(render_details),
        );
    }
}
