//! Sliders: native `<input type="range">`s, in a Bulma field.
//!
//! Generated from the widget mapping `slider.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `number` style `slider`.
pub const NUMBER_STYLE_SLIDER: &str = "slider";

/// Every style that the widget is registered for.
pub const SLIDER_STYLES: [&str; 1] = [NUMBER_STYLE_SLIDER];

/// The property `value` of a `number` widget.
pub const SLIDER_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property `minValue` of a `number` widget.
pub const SLIDER_PROP_MIN_VALUE: &str = retrace_core::PROP_MIN_VALUE;

/// The property `maxValue` of a `number` widget.
pub const SLIDER_PROP_MAX_VALUE: &str = retrace_core::PROP_MAX_VALUE;

/// The property for the amount a slider steps by: 1 by default.
pub const SLIDER_PROP_STEP: &str = "step";

/// Renders a number input as a native `<input type="range">`, in a Bulma field: a
/// number picked by dragging a thumb along a track, from its element's minimum value to
/// its maximum: the `slider` style ([`NUMBER_STYLE_SLIDER`]).  Bulma has no slider of
/// its own, so its look is the app's `slider.scss`, in the primary color.
///
/// The element's label slot is the field's label, above the slider, and its help and
/// error slots are below it, the error after the help, in Bulma's danger color.  A
/// slider with an error is in the danger color too.  The text of the description slot is
/// the slider's title, which assistive technologies read as its description (and which
/// shows as a tooltip): elements in the slot are left out.
///
/// The [`SLIDER_PROP_STEP`] property is passed on when it is set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the field's.
///
/// The slider shows its element's value, and reports the user's changes to it as they
/// drag, when the application listens for them.  It is disabled when its element isn't
/// enabled.  It reports the focus coming and going when the application listens for
/// them, and takes the focus when the application asks it to.
pub fn render_slider(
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
    let on_input = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("field"), element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                label {
                    "class": "label",
                    "for": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id()))])),
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
            div {
                "class": "control",
                input {
                    "id": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id()))])),
                    "data-retrace-id": "{element.id()}",
                    "type": "range",
                    "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-slider"), if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("is-danger") } else { retrace_core::PropValue::Null }])),
                    "value": retrace_dioxus::attribute(element.prop(SLIDER_PROP_VALUE)),
                    "min": retrace_dioxus::attribute(element.prop(SLIDER_PROP_MIN_VALUE)),
                    "max": retrace_dioxus::attribute(element.prop(SLIDER_PROP_MAX_VALUE)),
                    "step": retrace_dioxus::attribute(element.prop(SLIDER_PROP_STEP)),
                    "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                    "disabled": !enabled,
                    "aria-invalid": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                    "aria-describedby": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_HELP).is_empty() || !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id())), retrace_core::PropValue::from("-hint")]) } else { retrace_core::PropValue::Null }),
                    oninput: move |event: FormEvent| {
                        let Ok(number) = event.value().trim().parse::<f64>() else {
                            return;
                        };
                        let value = retrace_core::PropValue::from(number);
                        on_input.set_user_prop(SLIDER_PROP_VALUE, &value);
                        if on_input.listens_for(retrace_core::INPUT_VALUE) {
                            on_input.send_value(retrace_core::INPUT_VALUE, &value);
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
            }
            if !element.slot(retrace_core::SLOT_HELP).is_empty() || !element.slot(retrace_core::SLOT_ERROR).is_empty() {
                div {
                    "id": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id())), retrace_core::PropValue::from("-hint")])),
                    if !element.slot(retrace_core::SLOT_HELP).is_empty() {
                        p {
                            "class": "help",
                            {element.slot(retrace_core::SLOT_HELP).render()}
                        }
                    }
                    if !element.slot(retrace_core::SLOT_ERROR).is_empty() {
                        p {
                            "class": "help is-danger",
                            {element.slot(retrace_core::SLOT_ERROR).render()}
                        }
                    }
                }
            }
        }
    }
}

/// Register the widget for each style in [`SLIDER_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/tools.scss`, `slider.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    crate::design_system::install_asset(registration, "slider.scss");
    for style in SLIDER_STYLES {
        registration.register(retrace_core::IFACE_NUMBER, style, Arc::new(render_slider));
    }
}
