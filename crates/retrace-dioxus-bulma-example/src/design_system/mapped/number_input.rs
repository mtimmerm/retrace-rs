//! Number inputs: native `<input type="number">`s, in [Bulma's input](https://bulma.io/documentation/form/input/) style.
//!
//! Generated from the widget mapping `number_input.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `number` style `spinner`.
pub const NUMBER_STYLE_SPINNER: &str = "spinner";

/// Every style that the widget is registered for.
pub const NUMBER_STYLES: [&str; 1] = [NUMBER_STYLE_SPINNER];

/// The property `value` of a `number` widget.
pub const NUMBER_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property `minValue` of a `number` widget.
pub const NUMBER_PROP_MIN_VALUE: &str = retrace_core::PROP_MIN_VALUE;

/// The property `maxValue` of a `number` widget.
pub const NUMBER_PROP_MAX_VALUE: &str = retrace_core::PROP_MAX_VALUE;

/// The property `required` of a `number` widget.
pub const NUMBER_PROP_REQUIRED: &str = retrace_core::PROP_REQUIRED;

/// The property for the amount a number input steps by: a number (1 by default), or
/// `any`.
pub const NUMBER_PROP_STEP: &str = "step";

/// The property for a number input's size: `small`, `normal` (the default),
/// `medium`, or `large`.
pub const NUMBER_PROP_SIZE: &str = "size";

/// The property for whether a number input has rounded ends: a Boolean.
pub const NUMBER_PROP_ROUNDED: &str = "rounded";

/// The property for the text a number input shows when it is empty.
pub const NUMBER_PROP_PLACEHOLDER: &str = "placeholder";

/// Renders a number input as a native `<input type="number">`, with Bulma's `input`
/// class, in a Bulma field: a number, typed in, or stepped up and down, between its
/// element's minimum and maximum values: the `spinner` style ([`NUMBER_STYLE_SPINNER`]).
///
/// The element's label slot is the field's label, above the input, and its help and
/// error slots are below it, the error after the help.  An input with an error is in
/// Bulma's danger color.  The text of the description slot is the input's title, which
/// assistive technologies read as its description (and which shows as a tooltip):
/// elements in the slot are left out.
///
/// The [`NUMBER_PROP_SIZE`] and [`NUMBER_PROP_ROUNDED`] properties are Bulma's classes
/// for them, the [`NUMBER_PROP_STEP`] and [`NUMBER_PROP_PLACEHOLDER`] properties are
/// passed on when they are set, and the [`class`](retrace_dioxus::PROP_CLASS) is the
/// field's.
///
/// The input shows its element's value, and reports the user's changes to it as they
/// type or step it, when the application listens for them.  It is disabled when its
/// element isn't enabled.  It reports the focus coming and going when the application
/// listens for them, and takes the focus when the application asks it to.
pub fn render_number_input(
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
                    "type": "number",
                    "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("input"), match retrace_dioxus::text_of(&element.prop(NUMBER_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(NUMBER_PROP_ROUNDED)) { retrace_core::PropValue::from("is-rounded") } else { retrace_core::PropValue::Null }, if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("is-danger") } else { retrace_core::PropValue::Null }])),
                    "value": retrace_dioxus::attribute(element.prop(NUMBER_PROP_VALUE)),
                    "min": retrace_dioxus::attribute(element.prop(NUMBER_PROP_MIN_VALUE)),
                    "max": retrace_dioxus::attribute(element.prop(NUMBER_PROP_MAX_VALUE)),
                    "step": retrace_dioxus::attribute(element.prop(NUMBER_PROP_STEP)),
                    "placeholder": retrace_dioxus::attribute(element.prop(NUMBER_PROP_PLACEHOLDER)),
                    "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                    "required": retrace_dioxus::truthy(&element.prop(NUMBER_PROP_REQUIRED)),
                    "disabled": !enabled,
                    "aria-invalid": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                    "aria-describedby": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_HELP).is_empty() || !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id())), retrace_core::PropValue::from("-hint")]) } else { retrace_core::PropValue::Null }),
                    oninput: move |event: FormEvent| {
                        let Ok(number) = event.value().trim().parse::<f64>() else {
                            return;
                        };
                        let value = retrace_core::PropValue::from(number);
                        on_input.set_user_prop(NUMBER_PROP_VALUE, &value);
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

/// Register the widget for each style in [`NUMBER_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/input-textarea.scss`, `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/input-textarea.scss");
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in NUMBER_STYLES {
        registration.register(
            retrace_core::IFACE_NUMBER,
            style,
            Arc::new(render_number_input),
        );
    }
}
