//! Text areas: [`<wa-textarea>`](https://webawesome.com/docs/components/textarea).
//!
//! Generated from the widget mapping `textarea.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `stringInput` style `multiline`.
pub const STRING_INPUT_STYLE_MULTILINE: &str = "multiline";

/// Every style that the widget is registered for.
pub const TEXTAREA_STYLES: [&str; 1] = [STRING_INPUT_STYLE_MULTILINE];

/// The property `value` of a `stringInput` widget, passed on to the `value` attribute.
pub const TEXTAREA_PROP_VALUE: &str = retrace::PROP_VALUE;

/// The property `required` of a `stringInput` widget, passed on to the `required` attribute.
pub const TEXTAREA_PROP_REQUIRED: &str = retrace::PROP_REQUIRED;

/// The property for a text area's appearance: one of Web Awesome's, `filled`,
/// `outlined` (the default), or `filled-outlined`.
pub const TEXTAREA_PROP_APPEARANCE: &str = "appearance";

/// The property for a text area's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const TEXTAREA_PROP_SIZE: &str = "size";

/// The property for the number of lines a text area shows: 4 by default.
pub const TEXTAREA_PROP_ROWS: &str = "rows";

/// The property for how the user can resize a text area: `none`, `vertical` (the
/// default), `horizontal`, `both`, or `auto`, to fit its text.
pub const TEXTAREA_PROP_RESIZE: &str = "resize";

/// Renders a string input as a `<wa-textarea>`: text of more than one line.
///
/// The element's label slot is the text area's label, and its help and error slots are
/// its hint, the error after the help.  The text of the placeholder slot is the text
/// area's placeholder, and the text of the description slot is its title, which
/// assistive technologies read as its description (and which shows as a tooltip): the
/// component takes them as attributes, so elements in those slots are left out.  The
/// [`TEXTAREA_PROP_APPEARANCE`], [`TEXTAREA_PROP_SIZE`], [`TEXTAREA_PROP_ROWS`], and
/// [`TEXTAREA_PROP_RESIZE`] properties are passed on when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-textarea`'s.
///
/// The text area shows its element's value, and reports the user's changes to it as
/// they type, when the application listens for them: the crate's script copies them to
/// a hidden native input, which reports them.  It is disabled when its element isn't
/// enabled.  It reports the focus coming and going when the application listens for
/// them, and takes the focus when the application asks it to.
pub fn render_textarea(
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
        wa-textarea {
            "data-retrace-id": "{element.id()}",
            "class": Some(element.classes("")).filter(|class| !class.is_empty()),
            "value": retrace_dioxus::text_attribute(&element, TEXTAREA_PROP_VALUE),
            "required": retrace_dioxus::bool_property(&element, TEXTAREA_PROP_REQUIRED),
            "disabled": !enabled,
            "appearance": retrace_dioxus::text_attribute(&element, TEXTAREA_PROP_APPEARANCE),
            "size": retrace_dioxus::text_attribute(&element, TEXTAREA_PROP_SIZE),
            "rows": retrace_dioxus::text_attribute(&element, TEXTAREA_PROP_ROWS),
            "resize": retrace_dioxus::text_attribute(&element, TEXTAREA_PROP_RESIZE),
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
                    on_input.set_user_prop(TEXTAREA_PROP_VALUE, &value);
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

/// Register the widget for each style in [`TEXTAREA_STYLES`], with `registration`, and install
/// what it is made of: `textarea`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "textarea");
    for style in TEXTAREA_STYLES {
        registration.register(
            retrace::IFACE_STRING_INPUT,
            style,
            Arc::new(render_textarea),
        );
    }
}
