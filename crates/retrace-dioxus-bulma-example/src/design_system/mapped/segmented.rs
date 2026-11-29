//! Segmented selection groups' options: [Bulma's buttons](https://bulma.io/documentation/elements/button/).
//!
//! Generated from the widget mapping `segmented.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection` style `segmented`.
pub const SELECTION_STYLE_SEGMENTED: &str = "segmented";

/// Every style that the widget is registered for.
pub const SEGMENTED_STYLES: [&str; 1] = [SELECTION_STYLE_SEGMENTED];

/// The property `value` of a `selection` widget, passed on to the `class` attribute.
pub const SEGMENTED_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// Renders an option of a selection group as a native `<button>`, with Bulma's
/// `button` class, joined to the others in a
/// [segmented group](crate::design_system::render_segmented_group): the `segmented`
/// style ([`SELECTION_STYLE_SEGMENTED`]).  Its size is its group's.
///
/// The button is selected, in the primary color, when its element's value is `true`.
/// The element's icon and label slots are the button's label, and the text of its
/// description slot is the button's title, which assistive technologies read as its
/// description (and which shows as a tooltip): elements in the slot are left out.  Its
/// help and error slots aren't shown.  The [`class`](retrace_dioxus::PROP_CLASS) is the
/// `<button>`'s.
///
/// Clicking the button selects it, and the button reports that when the application
/// listens for it.  It is disabled when its element isn't enabled.  It reports the focus
/// coming and going when the application listens for them, and takes the focus when the
/// application asks it to.
pub fn render_segmented(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_click_when = enabled;
    let on_click = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        button {
            "data-retrace-id": "{element.id()}",
            "type": "button",
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("button"), match retrace_dioxus::text_of(&retrace_dioxus::context_value("size")).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(SEGMENTED_PROP_VALUE)) { retrace_core::PropValue::from("is-primary is-selected") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            "aria-pressed": retrace_dioxus::truthy(&element.prop(SEGMENTED_PROP_VALUE)),
            "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
            "disabled": !enabled,
            onclick: move |event: MouseEvent| {
                let checked = true;
                let value = retrace_core::PropValue::from(checked);
                on_click.set_user_prop(SEGMENTED_PROP_VALUE, &value);
                if on_click_when && on_click.listens_for(retrace_core::INPUT_VALUE) {
                    event.stop_propagation();
                    on_click.send_value(retrace_core::INPUT_VALUE, &value);
                }
            },
            onfocus: move |_: FocusEvent| {
                if on_focus.listens_for(retrace_core::INPUT_FOCUS) {
                    on_focus.send_event(retrace_core::INPUT_FOCUS);
                }
            },
            onblur: move |_: FocusEvent| {
                if on_blur.listens_for(retrace_core::INPUT_BLUR) {
                    on_blur.send_event(retrace_core::INPUT_BLUR);
                }
            },
            if !element.slot(retrace_core::SLOT_ICON).is_empty() {
                span {
                    "class": "icon",
                    {element.slot(retrace_core::SLOT_ICON).render()}
                }
            }
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                span {
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`SEGMENTED_STYLES`], with `registration`, and install
/// what it is made of: `bulma/elements/button.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/elements/button.scss");
    for style in SEGMENTED_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION,
            style,
            Arc::new(render_segmented),
        );
    }
}
