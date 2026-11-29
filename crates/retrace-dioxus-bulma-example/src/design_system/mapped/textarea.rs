//! Text areas: native `<textarea>`s, in [Bulma's textarea](https://bulma.io/documentation/form/textarea/) style.
//!
//! Generated from the widget mapping `textarea.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `string` style `multiline`.
pub const STRING_STYLE_MULTILINE: &str = "multiline";

/// Every style that the widget is registered for.
pub const TEXTAREA_STYLES: [&str; 1] = [STRING_STYLE_MULTILINE];

/// The property `value` of a `string` widget.
pub const TEXTAREA_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property `required` of a `string` widget.
pub const TEXTAREA_PROP_REQUIRED: &str = retrace_core::PROP_REQUIRED;

/// The property for a text area's size: `small`, `normal` (the default), `medium`, or
/// `large`.
pub const TEXTAREA_PROP_SIZE: &str = "size";

/// The property for the number of lines a text area shows.
pub const TEXTAREA_PROP_ROWS: &str = "rows";

/// The property for whether the user can't resize a text area: a Boolean.
pub const TEXTAREA_PROP_FIXED_SIZE: &str = "fixedSize";

/// Renders a string input as a native `<textarea>`, with Bulma's `textarea` class, in a
/// Bulma field: text of more than one line, the `multiline` style
/// ([`STRING_STYLE_MULTILINE`]).
///
/// The element's label slot is the field's label, above the text area, and its help and
/// error slots are below it, the error after the help.  A text area with an error is in
/// Bulma's danger color.  The text of the placeholder slot is the text area's
/// placeholder, and the text of the description slot is its title, which assistive
/// technologies read as its description (and which shows as a tooltip): elements in
/// those slots are left out.
///
/// The [`TEXTAREA_PROP_SIZE`] and [`TEXTAREA_PROP_FIXED_SIZE`] properties are Bulma's
/// classes for them, the [`TEXTAREA_PROP_ROWS`] property is passed on when it is set,
/// and the [`class`](retrace_dioxus::PROP_CLASS) is the field's.
///
/// The text area shows its element's value, and reports the user's changes to it as
/// they type, when the application listens for them.  It is disabled when its element
/// isn't enabled.  It reports the focus coming and going when the application listens
/// for them, and takes the focus when the application asks it to.
pub fn render_textarea(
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
                textarea {
                    "id": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id()))])),
                    "data-retrace-id": "{element.id()}",
                    "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("textarea"), match retrace_dioxus::text_of(&element.prop(TEXTAREA_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(TEXTAREA_PROP_FIXED_SIZE)) { retrace_core::PropValue::from("has-fixed-size") } else { retrace_core::PropValue::Null }, if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("is-danger") } else { retrace_core::PropValue::Null }])),
                    "rows": retrace_dioxus::attribute(element.prop(TEXTAREA_PROP_ROWS)),
                    "value": retrace_dioxus::attribute(element.prop(TEXTAREA_PROP_VALUE)),
                    "placeholder": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_PLACEHOLDER)),
                    "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                    "required": retrace_dioxus::truthy(&element.prop(TEXTAREA_PROP_REQUIRED)),
                    "disabled": !enabled,
                    "aria-invalid": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                    "aria-describedby": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_HELP).is_empty() || !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id())), retrace_core::PropValue::from("-hint")]) } else { retrace_core::PropValue::Null }),
                    oninput: move |event: FormEvent| {
                        let value = retrace_core::PropValue::from(event.value());
                        on_input.set_user_prop(TEXTAREA_PROP_VALUE, &value);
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

/// Register the widget for each style in [`TEXTAREA_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/input-textarea.scss`, `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/input-textarea.scss");
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in TEXTAREA_STYLES {
        registration.register(retrace_core::IFACE_STRING, style, Arc::new(render_textarea));
    }
}
