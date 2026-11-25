//! Number inputs: [`<wa-number-input>`](https://webawesome.com/docs/components/number-input).
//!
//! Generated from the widget mapping `number_input.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `numberInput` style `spinner`.
pub const NUMBER_INPUT_STYLE_SPINNER: &str = "spinner";

/// Every style that the widget is registered for.
pub const NUMBER_INPUT_STYLES: [&str; 1] = [NUMBER_INPUT_STYLE_SPINNER];

/// The property `value` of a `numberInput` widget, passed on to the `value` attribute.
pub const NUMBER_INPUT_PROP_VALUE: &str = retrace::PROP_VALUE;

/// The property `minValue` of a `numberInput` widget, passed on to the `min` attribute.
pub const NUMBER_INPUT_PROP_MIN_VALUE: &str = retrace::PROP_MIN_VALUE;

/// The property `maxValue` of a `numberInput` widget, passed on to the `max` attribute.
pub const NUMBER_INPUT_PROP_MAX_VALUE: &str = retrace::PROP_MAX_VALUE;

/// The property `required` of a `numberInput` widget, passed on to the `required` attribute.
pub const NUMBER_INPUT_PROP_REQUIRED: &str = retrace::PROP_REQUIRED;

/// The property for the amount a number input steps by: a number (1 by default), or
/// `any`.
pub const NUMBER_INPUT_PROP_STEP: &str = "step";

/// The property for a number input's appearance: one of Web Awesome's, `filled`,
/// `outlined` (the default), or `filled-outlined`.
pub const NUMBER_INPUT_PROP_APPEARANCE: &str = "appearance";

/// The property for a number input's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const NUMBER_INPUT_PROP_SIZE: &str = "size";

/// The property for whether a number input has rounded ends: a Boolean.
pub const NUMBER_INPUT_PROP_PILL: &str = "pill";

/// The property for the text a number input shows when it is empty.
pub const NUMBER_INPUT_PROP_PLACEHOLDER: &str = "placeholder";

/// The property for whether a number input's buttons that step it up and down are
/// hidden: a Boolean.
pub const NUMBER_INPUT_PROP_WITHOUT_STEPPERS: &str = "withoutSteppers";

/// Renders a number input as a `<wa-number-input>`: a number, typed in or stepped up and
/// down with its buttons, between its element's minimum and maximum values.
///
/// The element's label slot is the input's label, and its help and error slots are its
/// hint, the error after the help.  The text of the description slot is its title,
/// which assistive technologies read as its description (and which shows as a
/// tooltip): the component takes it as an attribute, so elements in the slot are left
/// out.  A number input has no placeholder slot: the placeholder is the
/// [`NUMBER_INPUT_PROP_PLACEHOLDER`] property.  The
/// [`NUMBER_INPUT_PROP_STEP`], [`NUMBER_INPUT_PROP_APPEARANCE`],
/// [`NUMBER_INPUT_PROP_SIZE`], [`NUMBER_INPUT_PROP_PILL`], and
/// [`NUMBER_INPUT_PROP_WITHOUT_STEPPERS`] properties are passed on when they are set, and
/// the [`class`](retrace_dioxus::PROP_CLASS) is the `wa-number-input`'s.
///
/// The input shows its element's value, and reports the user's changes to it, when the
/// application listens for them and the text is a number: the crate's script reports
/// them through the presenter's [DOM event channel](retrace_dioxus::dom_events), since
/// Dioxus can't read them.  It is disabled when its element
/// isn't enabled.  It reports the focus coming and going when the application listens
/// for them, and takes the focus when the application asks it to.
pub fn render_number_input(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    element.on_dom_event("value", |element, value| {
        let number = value
            .as_number()
            .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));
        let Some(number) = number else {
            return;
        };
        let value = retrace::PropValue::from(number);
        element.set_user_prop(NUMBER_INPUT_PROP_VALUE, &value);
        if element.listens_for(retrace::INPUT_VALUE) {
            element.send_value(retrace::INPUT_VALUE, &value);
        }
    });
    let enabled = element
        .prop(retrace::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        wa-number-input {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "value": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_VALUE)),
            "min": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_MIN_VALUE)),
            "max": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_MAX_VALUE)),
            "step": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_STEP)),
            "required": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_REQUIRED)),
            "disabled": !enabled,
            "appearance": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_APPEARANCE)),
            "size": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_SIZE)),
            "pill": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(NUMBER_INPUT_PROP_PILL)) { retrace::PropValue::from("") } else { retrace::PropValue::Null }),
            "placeholder": retrace_dioxus::attribute(element.prop(NUMBER_INPUT_PROP_PLACEHOLDER)),
            "without-steppers": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(NUMBER_INPUT_PROP_WITHOUT_STEPPERS)) { retrace::PropValue::from("") } else { retrace::PropValue::Null }),
            "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace::SLOT_DESCRIPTION)),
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
            if !element.slot(retrace::SLOT_LABEL).is_empty() {
                span {
                    "slot": "label",
                    {element.slot(retrace::SLOT_LABEL).render()}
                }
            }
            if !element.slot(retrace::SLOT_HELP).is_empty() {
                span {
                    "slot": "hint",
                    {element.slot(retrace::SLOT_HELP).render()}
                }
            }
            if !element.slot(retrace::SLOT_ERROR).is_empty() {
                span {
                    "slot": "hint",
                    "class": "retrace-error",
                    {element.slot(retrace::SLOT_ERROR).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`NUMBER_INPUT_STYLES`], with `registration`, and install
/// what it is made of: `number-input`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "number-input");
    for style in NUMBER_INPUT_STYLES {
        registration.register(
            retrace::IFACE_NUMBER_INPUT,
            style,
            Arc::new(render_number_input),
        );
    }
}
