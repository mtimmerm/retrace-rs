//! Text inputs: [`<wa-input>`](https://webawesome.com/docs/components/input).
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

/// The property `value` of a `stringInput` widget, passed on to the `value` attribute.
pub const INPUT_PROP_VALUE: &str = retrace::PROP_VALUE;

/// The property `required` of a `stringInput` widget, passed on to the `required` attribute.
pub const INPUT_PROP_REQUIRED: &str = retrace::PROP_REQUIRED;

/// The property for an input's appearance: one of Web Awesome's, `filled`,
/// `outlined` (the default), or `filled-outlined`.
pub const INPUT_PROP_APPEARANCE: &str = "appearance";

/// The property for an input's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const INPUT_PROP_SIZE: &str = "size";

/// The property for whether an input has rounded ends: a Boolean.
pub const INPUT_PROP_PILL: &str = "pill";

/// The property for whether an input has a button that clears it when it isn't
/// empty: a Boolean.
pub const INPUT_PROP_WITH_CLEAR: &str = "withClear";

/// The property for whether a password input has a button that shows and hides the
/// password: a Boolean.
pub const INPUT_PROP_PASSWORD_TOGGLE: &str = "passwordToggle";

/// Renders a string input as a `<wa-input>`: a single line of text.
///
/// The style is the input's type: `text` ([`STRING_INPUT_STYLE_TEXT`]), `password`,
/// `email`, `url`, `tel`, or `search`: see [`INPUT_TYPES`].  The element's label slot is
/// the input's label, and its help and error slots are the input's hint, the error after
/// the help.  The text of the placeholder slot is the input's placeholder, and the text
/// of the description slot is its title, which assistive technologies read as its
/// description (and which shows as a tooltip): the component takes them as attributes,
/// so elements in those slots are left out.  The [`INPUT_PROP_APPEARANCE`],
/// [`INPUT_PROP_SIZE`], [`INPUT_PROP_PILL`], [`INPUT_PROP_WITH_CLEAR`], and
/// [`INPUT_PROP_PASSWORD_TOGGLE`] properties are passed on when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-input`'s.
///
/// The input shows its element's value, and reports the user's changes to it as they
/// type, when the application listens for them: the crate's script copies them to a
/// hidden native input, which reports them.  It is disabled when its element isn't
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
        .prop(retrace::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_focus = element.clone();
    let on_blur = element.clone();
    let on_input = element.clone();
    rsx! {
        wa-input {
            "data-retrace-id": "{element.id()}",
            "class": Some(element.classes("")).filter(|class| !class.is_empty()),
            "type": types,
            "value": retrace_dioxus::text_attribute(&element, INPUT_PROP_VALUE),
            "required": retrace_dioxus::bool_property(&element, INPUT_PROP_REQUIRED),
            "disabled": !enabled,
            "appearance": retrace_dioxus::text_attribute(&element, INPUT_PROP_APPEARANCE),
            "size": retrace_dioxus::text_attribute(&element, INPUT_PROP_SIZE),
            "pill": retrace_dioxus::flag_attribute(&element, INPUT_PROP_PILL),
            "with-clear": retrace_dioxus::flag_attribute(&element, INPUT_PROP_WITH_CLEAR),
            "password-toggle": retrace_dioxus::flag_attribute(&element, INPUT_PROP_PASSWORD_TOGGLE),
            "placeholder": retrace_dioxus::slot_text(&element, retrace::SLOT_PLACEHOLDER),
            "title": retrace_dioxus::slot_text(&element, retrace::SLOT_DESCRIPTION),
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
                "type": "hidden",
                "data-retrace-value": "",
                oninput: move |event: FormEvent| {
                    let value = retrace::PropValue::from(event.value());
                    on_input.set_user_prop(INPUT_PROP_VALUE, &value);
                    if on_input.listens_for(retrace::INPUT_VALUE) {
                        event.stop_propagation();
                        on_input.send_value(retrace::INPUT_VALUE, &value);
                    }
                },
            }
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

/// Register the widget for each style in [`INPUT_STYLES`], with `registration`, and install
/// what it is made of: `input`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "input");
    for style in INPUT_STYLES {
        registration.register(retrace::IFACE_STRING_INPUT, style, Arc::new(render_input));
    }
}
