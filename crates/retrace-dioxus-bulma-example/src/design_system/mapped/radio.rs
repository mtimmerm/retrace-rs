//! Radio buttons: native `<input type="radio">`s, in [Bulma's radio](https://bulma.io/documentation/form/radio/) style.
//!
//! Generated from the widget mapping `radio.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection` style `radio`.
pub const SELECTION_STYLE_RADIO: &str = "radio";

/// Every style that the widget is registered for.
pub const RADIO_STYLES: [&str; 1] = [SELECTION_STYLE_RADIO];

/// The property `id` of a `selection` widget.
pub const RADIO_PROP_ID: &str = retrace_core::PROP_ID;

/// The property `value` of a `selection` widget.
pub const RADIO_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// Renders an option of a selection group as a native `<input type="radio">`, in a
/// `<label>` with Bulma's `radio` class, with the element's icon and label slots after
/// it, in a [radio group](crate::design_system::render_radio_group): the `radio` style
/// ([`SELECTION_STYLE_RADIO`]).  The radio button is checked when its element's value is
/// `true`.  The text of its description slot is its title, which assistive technologies
/// read as its description (and which shows as a tooltip): elements in the slot are left
/// out.  Its help and error slots aren't shown.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<label>`'s.
///
/// The radio button reports the user's checking it when the application listens for it.
/// It is disabled when its element isn't enabled.  It reports the focus coming and going
/// when the application listens for them, and takes the focus when the application asks
/// it to.
pub fn render_radio(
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
    let on_change = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        label {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("radio"), element.prop(retrace_dioxus::PROP_CLASS)])),
            input {
                "data-retrace-id": "{element.id()}",
                "type": "radio",
                "name": retrace_dioxus::attribute(retrace_dioxus::context_value("group")),
                "value": retrace_dioxus::attribute(element.prop(RADIO_PROP_ID)),
                "checked": retrace_dioxus::truthy(&element.prop(RADIO_PROP_VALUE)),
                "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                "disabled": !enabled,
                onchange: move |_: FormEvent| {
                    let checked = true;
                    let value = retrace_core::PropValue::from(checked);
                    on_change.set_user_prop(RADIO_PROP_VALUE, &value);
                    if on_change.listens_for(retrace_core::INPUT_VALUE) {
                        on_change.send_value(retrace_core::INPUT_VALUE, &value);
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
            }
            {retrace_dioxus::text_of(&retrace_core::PropValue::from(" ")).unwrap_or_default()}
            {element.slot(retrace_core::SLOT_ICON).render()}
            {element.slot(retrace_core::SLOT_LABEL).render()}
        }
    }
}

/// Register the widget for each style in [`RADIO_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/checkbox-radio.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/checkbox-radio.scss");
    for style in RADIO_STYLES {
        registration.register(retrace_core::IFACE_SELECTION, style, Arc::new(render_radio));
    }
}
