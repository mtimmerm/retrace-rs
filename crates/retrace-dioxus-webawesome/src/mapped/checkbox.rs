//! Checkboxes: [`<wa-checkbox>`](https://webawesome.com/docs/components/checkbox).
//!
//! Generated from the widget mapping `checkbox.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `booleanInput` style `checkbox`.
pub const BOOLEAN_INPUT_STYLE_CHECKBOX: &str = "checkbox";

/// Every style that the widget is registered for.
pub const CHECKBOX_STYLES: [&str; 1] = [BOOLEAN_INPUT_STYLE_CHECKBOX];

/// The property `value` of a `booleanInput` widget, passed on to the `checked` attribute.
pub const CHECKBOX_PROP_VALUE: &str = retrace::PROP_VALUE;

/// The property `required` of a `booleanInput` widget, passed on to the `required` attribute.
pub const CHECKBOX_PROP_REQUIRED: &str = retrace::PROP_REQUIRED;

/// The property for a check box's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const CHECKBOX_PROP_SIZE: &str = "size";

/// Renders a Boolean input as a `<wa-checkbox>`: a check box, which is on when its element's
/// value is `true`.
///
/// The element's label slot is the check box's label, and its help and error slots are its
/// hint, the error after the help.  The text of the description slot is its title,
/// which assistive technologies read as its description (and which shows as a
/// tooltip): the component takes it as an attribute, so elements in the slot are left
/// out.  The
/// [`CHECKBOX_PROP_SIZE`] property is passed on when it is set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-checkbox`'s.
///
/// The check box reports the user's changes to it when the application listens for them:
/// the crate's script copies them to a hidden native check box, which reports them.  It
/// is disabled when its element isn't enabled.  It reports the focus coming and going
/// when the application listens for them, and takes the focus when the application
/// asks it to.
pub fn render_checkbox(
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
    let on_focus = element.clone();
    let on_blur = element.clone();
    let on_input = element.clone();
    rsx! {
        wa-checkbox {
            "data-retrace-id": "{element.id()}",
            "class": Some(element.classes("")).filter(|class| !class.is_empty()),
            "checked": retrace_dioxus::bool_property(&element, CHECKBOX_PROP_VALUE),
            "required": retrace_dioxus::bool_property(&element, CHECKBOX_PROP_REQUIRED),
            "disabled": !enabled,
            "size": retrace_dioxus::text_attribute(&element, CHECKBOX_PROP_SIZE),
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
                "type": "checkbox",
                "hidden": "true",
                "data-retrace-value": "",
                "checked": retrace_dioxus::bool_property(&element, CHECKBOX_PROP_VALUE),
                oninput: move |event: FormEvent| {
                    let checked = event.checked();
                    let value = retrace::PropValue::from(checked);
                    on_input.set_user_prop(CHECKBOX_PROP_VALUE, &value);
                    if on_input.listens_for(retrace::INPUT_VALUE) {
                        event.stop_propagation();
                        on_input.send_value(retrace::INPUT_VALUE, &value);
                    }
                },
            }
            {element.slot(retrace::SLOT_LABEL).render()}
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

/// Register the widget for each style in [`CHECKBOX_STYLES`], with `registration`, and install
/// what it is made of: `checkbox`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "checkbox");
    for style in CHECKBOX_STYLES {
        registration.register(
            retrace::IFACE_BOOLEAN_INPUT,
            style,
            Arc::new(render_checkbox),
        );
    }
}
