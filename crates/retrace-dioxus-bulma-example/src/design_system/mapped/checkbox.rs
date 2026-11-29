//! Checkboxes: native `<input type="checkbox">`s, in [Bulma's checkbox](https://bulma.io/documentation/form/checkbox/) style.
//!
//! Generated from the widget mapping `checkbox.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `booleanInput` style `checkbox`.
pub const BOOLEAN_INPUT_STYLE_CHECKBOX: &str = "checkbox";

/// Every style that the widget is registered for.
pub const CHECKBOX_STYLES: [&str; 1] = [BOOLEAN_INPUT_STYLE_CHECKBOX];

/// The property `value` of a `booleanInput` widget.
pub const CHECKBOX_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property `required` of a `booleanInput` widget.
pub const CHECKBOX_PROP_REQUIRED: &str = retrace_core::PROP_REQUIRED;

/// Renders a Boolean input as a native `<input type="checkbox">`, in a `<label>` with
/// Bulma's `checkbox` class, in a Bulma field: a check box, which is checked when its
/// element's value is `true`, with the element's label slot after it.
///
/// The element's help and error slots are below the check box, the error after the
/// help, in Bulma's danger color.  The text of the description slot is the check box's
/// title, which assistive technologies read as its description (and which shows as a
/// tooltip): elements in the slot are left out.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the field's.
///
/// The check box reports the user's changes to it when the application listens for
/// them.  It is disabled when its element isn't enabled.  It reports the focus coming
/// and going when the application listens for them, and takes the focus when the
/// application asks it to.
pub fn render_checkbox(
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
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("field"), element.prop(retrace_dioxus::PROP_CLASS)])),
            div {
                "class": "control",
                label {
                    "class": "checkbox",
                    input {
                        "id": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id()))])),
                        "data-retrace-id": "{element.id()}",
                        "type": "checkbox",
                        "checked": retrace_dioxus::truthy(&element.prop(CHECKBOX_PROP_VALUE)),
                        "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                        "required": retrace_dioxus::truthy(&element.prop(CHECKBOX_PROP_REQUIRED)),
                        "disabled": !enabled,
                        "aria-invalid": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                        "aria-describedby": retrace_dioxus::attribute(if !element.slot(retrace_core::SLOT_HELP).is_empty() || !element.slot(retrace_core::SLOT_ERROR).is_empty() { retrace_dioxus::concat(&[retrace_core::PropValue::from("retrace-"), retrace_core::PropValue::from(f64::from(element.id())), retrace_core::PropValue::from("-hint")]) } else { retrace_core::PropValue::Null }),
                        onchange: move |event: FormEvent| {
                            let checked = event.checked();
                            let value = retrace_core::PropValue::from(checked);
                            on_change.set_user_prop(CHECKBOX_PROP_VALUE, &value);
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
                    {element.slot(retrace_core::SLOT_LABEL).render()}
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

/// Register the widget for each style in [`CHECKBOX_STYLES`], with `registration`, and install
/// what it is made of: `bulma/form/checkbox-radio.scss`, `bulma/form/tools.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/form/checkbox-radio.scss");
    crate::design_system::install_asset(registration, "bulma/form/tools.scss");
    for style in CHECKBOX_STYLES {
        registration.register(
            retrace_core::IFACE_BOOLEAN_INPUT,
            style,
            Arc::new(render_checkbox),
        );
    }
}
