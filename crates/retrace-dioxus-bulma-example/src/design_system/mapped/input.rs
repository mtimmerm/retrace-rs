//! Text inputs: native `<input>`s, in [Bulma's input](https://bulma.io/documentation/form/input/) style.
//!
//! Generated from the widget mapping `input.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `stringInput` style, separated from the others by `-`.
pub const INPUT_TYPES: [&str; 6] = ["text", "password", "email", "url", "tel", "search"];

/// The `stringInput` style `text`.
pub const STRING_INPUT_STYLE_TEXT: &str = "text";

/// The `stringInput` style `password`.
pub const STRING_INPUT_STYLE_PASSWORD: &str = "password";

/// The `stringInput` style `email`.
pub const STRING_INPUT_STYLE_EMAIL: &str = "email";

/// The `stringInput` style `url`.
pub const STRING_INPUT_STYLE_URL: &str = "url";

/// The `stringInput` style `tel`.
pub const STRING_INPUT_STYLE_TEL: &str = "tel";

/// The `stringInput` style `search`.
pub const STRING_INPUT_STYLE_SEARCH: &str = "search";

/// Every style that the widget is registered for.
pub const INPUT_STYLES: [&str; 6] = [
    STRING_INPUT_STYLE_TEXT,
    STRING_INPUT_STYLE_PASSWORD,
    STRING_INPUT_STYLE_EMAIL,
    STRING_INPUT_STYLE_URL,
    STRING_INPUT_STYLE_TEL,
    STRING_INPUT_STYLE_SEARCH,
];

/// The property `value` of a `stringInput` widget.
pub const INPUT_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property `required` of a `stringInput` widget.
pub const INPUT_PROP_REQUIRED: &str = retrace_core::PROP_REQUIRED;

/// The property for an input's size: `small`, `normal` (the default), `medium`, or
/// `large`.
pub const INPUT_PROP_SIZE: &str = "size";

/// The property for whether an input has rounded ends: a Boolean.
pub const INPUT_PROP_ROUNDED: &str = "rounded";

/// Renders a string input as a native `<input>`, with Bulma's `input` class, in a
/// Bulma field: a single line of text.
///
/// The style is the input's type: `text` ([`STRING_INPUT_STYLE_TEXT`]), `password`,
/// `email`, `url`, `tel`, or `search`: see [`INPUT_TYPES`].  The element's label slot is
/// the field's label, above the input, and its help and error slots are below it, the
/// error after the help.  An input with an error is in Bulma's danger color.  The text
/// of the placeholder slot is the input's placeholder, and the text of the description
/// slot is its title, which assistive technologies read as its description (and which
/// shows as a tooltip): elements in those slots are left out.
///
/// The [`INPUT_PROP_SIZE`] and [`INPUT_PROP_ROUNDED`] properties are Bulma's classes for
/// them, and the [`class`](retrace_dioxus::PROP_CLASS) is the field's.
///
/// The input shows its element's value, and reports the user's changes to it as they
/// type, when the application listens for them.  It is disabled when its element isn't
/// enabled.  It reports the focus coming and going when the application listens for
/// them, and takes the focus when the application asks it to.
pub fn render_input(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let mut parts = style.split('-');
    let types = parts.next().unwrap_or_default();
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
                    "type": retrace_dioxus::attribute(retrace_core::PropValue::from(types)),
                    "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("input"), match retrace_dioxus::text_of(&element.prop(INPUT_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(INPUT_PROP_ROUNDED)) { retrace_core::PropValue::from("is-rounded") } else { retrace_core::PropValue::Null }, if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("is-danger") } else { retrace_core::PropValue::Null }])),
                    "value": retrace_dioxus::attribute(element.prop(INPUT_PROP_VALUE)),
                    "placeholder": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_PLACEHOLDER)),
                    "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                    "required": retrace_dioxus::truthy(&element.prop(INPUT_PROP_REQUIRED)),
                    "disabled": !enabled,
                    "aria-invalid": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                    "aria-describedby": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_HELP).is_empty() || !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id())), retrace_core::PropValue::from("-hint")]) } else { retrace_core::PropValue::Null }),
                    oninput: move |event: FormEvent| {
                        let value = retrace_core::PropValue::from(event.value());
                        on_input.set_user_prop(INPUT_PROP_VALUE, &value);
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

/// Register the widget for each style in [`INPUT_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/input-textarea.scss`, `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/input-textarea.scss");
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in INPUT_STYLES {
        registration.register(
            retrace_core::IFACE_STRING_INPUT,
            style,
            Arc::new(render_input),
        );
    }
}
