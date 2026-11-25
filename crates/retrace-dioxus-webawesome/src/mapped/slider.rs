//! Sliders: native `<input type="range">`s, which Web Awesome's native styles give the
//! look of its [`<wa-slider>`](https://webawesome.com/docs/components/slider).
//!
//! Generated from the widget mapping `slider.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `numberInput` style `slider`.
pub const NUMBER_INPUT_STYLE_SLIDER: &str = "slider";

/// Every style that the widget is registered for.
pub const SLIDER_STYLES: [&str; 1] = [NUMBER_INPUT_STYLE_SLIDER];

/// The property `value` of a `numberInput` widget.
pub const SLIDER_PROP_VALUE: &str = retrace::PROP_VALUE;

/// The property `minValue` of a `numberInput` widget.
pub const SLIDER_PROP_MIN_VALUE: &str = retrace::PROP_MIN_VALUE;

/// The property `maxValue` of a `numberInput` widget.
pub const SLIDER_PROP_MAX_VALUE: &str = retrace::PROP_MAX_VALUE;

/// The property for the amount a slider steps by: 1 by default.
pub const SLIDER_PROP_STEP: &str = "step";

/// The property for a slider's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const SLIDER_PROP_SIZE: &str = "size";

/// Renders a number input as a native `<input type="range">`, which Web Awesome's native
/// styles give the look of its `<wa-slider>`: a number picked by dragging a thumb along
/// a track, from its element's minimum value to its maximum.
///
/// The slider is in a field, with the element's label slot in a `<label>` above it, and
/// its help and error slots below it, as its hint, the error after the help.  A slider
/// with an error is invalid, in Web Awesome's danger color.  The text of the
/// description slot is the slider's title, which assistive technologies read as its
/// description (and which shows as a tooltip): elements in the slot are left out.  The
/// placeholder slot isn't shown.
///
/// The [`SLIDER_PROP_SIZE`] property is Web Awesome's class for it, the
/// [`SLIDER_PROP_STEP`] property is passed on when it is set, and the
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
        .prop(retrace::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_input = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace::PropValue::from("retrace-field"), retrace_dioxus::concat(&[retrace::PropValue::from("wa-size-"), retrace_dioxus::first_truthy([element.prop(SLIDER_PROP_SIZE), retrace::PropValue::from("m")])]), if !element.slot(retrace::SLOT_ERROR).is_empty() { retrace::PropValue::from("wa-invalid") } else { retrace::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            if !element.slot(retrace::SLOT_LABEL).is_empty() {
                label {
                    "for": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace::PropValue::from("retrace-"), retrace::PropValue::from(f64::from(element.id()))])),
                    {element.slot(retrace::SLOT_LABEL).render()}
                }
            }
            input {
                "id": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace::PropValue::from("retrace-"), retrace::PropValue::from(f64::from(element.id()))])),
                "data-retrace-id": "{element.id()}",
                "type": "range",
                "value": retrace_dioxus::attribute(element.prop(SLIDER_PROP_VALUE)),
                "min": retrace_dioxus::attribute(element.prop(SLIDER_PROP_MIN_VALUE)),
                "max": retrace_dioxus::attribute(element.prop(SLIDER_PROP_MAX_VALUE)),
                "step": retrace_dioxus::attribute(element.prop(SLIDER_PROP_STEP)),
                "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace::SLOT_DESCRIPTION)),
                "disabled": !enabled,
                "aria-invalid": retrace_dioxus::attribute(if !element.slot(retrace::SLOT_ERROR).is_empty() { retrace::PropValue::from("true") } else { retrace::PropValue::Null }),
                "aria-describedby": retrace_dioxus::attribute(if !element.slot(retrace::SLOT_HELP).is_empty() || !element.slot(retrace::SLOT_ERROR).is_empty() { retrace_dioxus::concat(&[retrace::PropValue::from("retrace-"), retrace::PropValue::from(f64::from(element.id())), retrace::PropValue::from("-hint")]) } else { retrace::PropValue::Null }),
                oninput: move |event: FormEvent| {
                    let Ok(number) = event.value().trim().parse::<f64>() else {
                        return;
                    };
                    let value = retrace::PropValue::from(number);
                    on_input.set_user_prop(SLIDER_PROP_VALUE, &value);
                    if on_input.listens_for(retrace::INPUT_VALUE) {
                        on_input.send_value(retrace::INPUT_VALUE, &value);
                    }
                },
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
            }
            if !element.slot(retrace::SLOT_HELP).is_empty() || !element.slot(retrace::SLOT_ERROR).is_empty() {
                div {
                    "id": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace::PropValue::from("retrace-"), retrace::PropValue::from(f64::from(element.id())), retrace::PropValue::from("-hint")])),
                    "class": "retrace-hint",
                    {element.slot(retrace::SLOT_HELP).render()}
                    if !element.slot(retrace::SLOT_ERROR).is_empty() {
                        span {
                            "class": "retrace-error",
                            {element.slot(retrace::SLOT_ERROR).render()}
                        }
                    }
                }
            }
        }
    }
}

/// Register the widget for each style in [`SLIDER_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in SLIDER_STYLES {
        registration.register(retrace::IFACE_NUMBER_INPUT, style, Arc::new(render_slider));
    }
}
