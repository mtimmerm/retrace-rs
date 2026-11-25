//! Radios: [`<wa-radio>`](https://webawesome.com/docs/components/radio).
//!
//! Generated from the widget mapping `radio.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `selection` style, separated from the others by `-`.
pub const RADIO_APPEARANCES: [&str; 2] = ["radio", "segmented"];

/// The `selection` style `radio`.
pub const SELECTION_STYLE_RADIO: &str = "radio";

/// The `selection` style `segmented`.
pub const SELECTION_STYLE_SEGMENTED: &str = "segmented";

/// Every style that the widget is registered for.
pub const RADIO_STYLES: [&str; 2] = [SELECTION_STYLE_RADIO, SELECTION_STYLE_SEGMENTED];

/// The property `id` of a `selection` widget, passed on to the `value` attribute.
pub const RADIO_PROP_ID: &str = retrace::PROP_ID;

/// The property `value` of a `selection` widget, passed on to the `data-retrace-checked` attribute.
pub const RADIO_PROP_VALUE: &str = retrace::PROP_VALUE;

/// Renders an option of a selection group as a `<wa-radio>`, in a
/// [`<wa-radio-group>`](crate::render_radio_group): a radio button in the `radio` style
/// ([`SELECTION_STYLE_RADIO`]), or a button joined to the others in the `segmented`
/// style ([`SELECTION_STYLE_SEGMENTED`]).
///
/// The radio's value is its element's ID, and it is checked when its element's value
/// is `true`.  The element's icon and label slots are the radio's label, and the text
/// of its description slot is the radio's `aria-description` (elements in the slot are
/// left out).  Its help and error slots aren't shown.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-radio`'s.
///
/// The radio reports the user's changes to it when the application listens for them:
/// the crate's script copies them to a hidden native check box, which reports them.  It
/// is disabled when its element isn't enabled.  It reports the focus coming and going
/// when the application listens for them, and takes the focus when the application
/// asks it to.
pub fn render_radio(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let mut parts = style.split('-');
    let appearances = match parts.next().unwrap_or_default() {
        "radio" => "default",
        "segmented" => "button",
        other => other,
    };
    let enabled = element
        .prop(retrace::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_focus = element.clone();
    let on_blur = element.clone();
    let on_input = element.clone();
    rsx! {
        wa-radio {
            "data-retrace-id": "{element.id()}",
            "class": Some(element.classes("")).filter(|class| !class.is_empty()),
            "appearance": appearances,
            "value": retrace_dioxus::text_attribute(&element, RADIO_PROP_ID),
            "data-retrace-checked": retrace_dioxus::bool_property(&element, RADIO_PROP_VALUE),
            "disabled": !enabled,
            "aria-description": retrace_dioxus::slot_text(&element, retrace::SLOT_DESCRIPTION),
            onfocus: move |_: FocusEvent| {
                if on_focus.listens_for(retrace::INPUT_FOCUS) {
                    on_focus.send_event(retrace::INPUT_FOCUS);
                }
            },
            onblur: move |_: FocusEvent| {
                if on_blur.listens_for(retrace::INPUT_BLUR) {
                    on_blur.send_event(retrace::INPUT_BLUR);
                }
            },
            input {
                "type": "checkbox",
                "hidden": "true",
                "data-retrace-value": "",
                "checked": retrace_dioxus::bool_property(&element, RADIO_PROP_VALUE),
                oninput: move |event: FormEvent| {
                    let checked = event.checked();
                    let value = retrace::PropValue::from(checked);
                    on_input.set_user_prop(RADIO_PROP_VALUE, &value);
                    if on_input.listens_for(retrace::INPUT_VALUE) {
                        event.stop_propagation();
                        on_input.send_value(retrace::INPUT_VALUE, &value);
                    }
                },
            }
            {element.slot(retrace::SLOT_ICON).render()}
            {element.slot(retrace::SLOT_LABEL).render()}
        }
    }
}

/// Register the widget for each style in [`RADIO_STYLES`], with `registration`, and install
/// what it is made of: `radio`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "radio");
    for style in RADIO_STYLES {
        registration.register(retrace::IFACE_SELECTION, style, Arc::new(render_radio));
    }
}
