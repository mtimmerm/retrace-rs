//! Switches: [`<wa-switch>`](https://webawesome.com/docs/components/switch).
//!
//! Generated from the widget mapping `switch.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `booleanInput` style `switch`.
pub const BOOLEAN_INPUT_STYLE_SWITCH: &str = "switch";

/// Every style that the widget is registered for.
pub const SWITCH_STYLES: [&str; 1] = [BOOLEAN_INPUT_STYLE_SWITCH];

/// The property `value` of a `booleanInput` widget, passed on to the `checked` attribute.
pub const SWITCH_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property `required` of a `booleanInput` widget, passed on to the `required` attribute.
pub const SWITCH_PROP_REQUIRED: &str = retrace_core::PROP_REQUIRED;

/// The property for a switch's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const SWITCH_PROP_SIZE: &str = "size";

/// Renders a Boolean input as a `<wa-switch>`: a switch, which is on when its element's
/// value is `true`.
///
/// The element's label slot is the switch's label, and its help and error slots are its
/// hint, the error after the help.  The text of the description slot is its title,
/// which assistive technologies read as its description (and which shows as a
/// tooltip): the component takes it as an attribute, so elements in the slot are left
/// out.  The
/// [`SWITCH_PROP_SIZE`] property is passed on when it is set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-switch`'s.
///
/// The switch reports the user's changes to it when the application listens for them:
/// the crate's script reports them through the presenter's
/// [DOM event channel](retrace_dioxus::dom_events), since Dioxus can't read them.  It
/// is disabled when its element isn't enabled.  It reports the focus coming and going
/// when the application listens for them, and takes the focus when the application
/// asks it to.
pub fn render_switch(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    element.on_dom_event("checked", |element, value| {
        let Some(checked) = value.as_bool() else {
            return;
        };
        let value = retrace_core::PropValue::from(checked);
        element.set_user_prop(SWITCH_PROP_VALUE, &value);
        if element.listens_for(retrace_core::INPUT_VALUE) {
            element.send_value(retrace_core::INPUT_VALUE, &value);
        }
    });
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        wa-switch {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "checked": retrace_dioxus::truthy(&element.prop(SWITCH_PROP_VALUE)),
            "required": retrace_dioxus::attribute(element.prop(SWITCH_PROP_REQUIRED)),
            "disabled": !enabled,
            "size": retrace_dioxus::attribute(element.prop(SWITCH_PROP_SIZE)),
            "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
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
            {element.slot(retrace_core::SLOT_LABEL).render()}
            if !element.slot(retrace_core::SLOT_HELP).is_empty() {
                span {
                    "slot": "hint",
                    {element.slot(retrace_core::SLOT_HELP).render()}
                }
            }
            if !element.slot(retrace_core::SLOT_ERROR).is_empty() {
                span {
                    "slot": "hint",
                    "class": "retrace-error",
                    {element.slot(retrace_core::SLOT_ERROR).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`SWITCH_STYLES`], with `registration`, and install
/// what it is made of: `switch`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "switch");
    for style in SWITCH_STYLES {
        registration.register(
            retrace_core::IFACE_BOOLEAN_INPUT,
            style,
            Arc::new(render_switch),
        );
    }
}
