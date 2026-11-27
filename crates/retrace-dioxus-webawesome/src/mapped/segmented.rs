//! Segmented selection groups' options: [`<wa-radio>`](https://webawesome.com/docs/components/radio)
//! buttons.
//!
//! Generated from the widget mapping `segmented.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection` style `segmented`.
pub const SELECTION_STYLE_SEGMENTED: &str = "segmented";

/// Every style that the widget is registered for.
pub const SEGMENTED_STYLES: [&str; 1] = [SELECTION_STYLE_SEGMENTED];

/// The property `id` of a `selection` widget, passed on to the `value` attribute.
pub const SEGMENTED_PROP_ID: &str = retrace_core::PROP_ID;

/// The property `value` of a `selection` widget, passed on to the `data-retrace-checked` attribute.
pub const SEGMENTED_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// Renders an option of a selection group as a `<wa-radio>` button, joined to the others
/// in a [`<wa-radio-group>`](crate::render_segmented_group): the `segmented` style
/// ([`SELECTION_STYLE_SEGMENTED`]).
///
/// The radio's value is its element's ID, and it is checked when its element's value
/// is `true`.  The element's icon and label slots are the button's label, and the text
/// of its description slot is the radio's `aria-description` (elements in the slot are
/// left out).  Its help and error slots aren't shown.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-radio`'s.
///
/// The radio reports the user's changes to it when the application listens for them:
/// the crate's script reports them through the presenter's
/// [DOM event channel](retrace_dioxus::dom_events), since Dioxus can't read them.  It
/// is disabled when its element isn't enabled.  It reports the focus coming and going
/// when the application listens for them, and takes the focus when the application
/// asks it to.
pub fn render_segmented(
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
        element.set_user_prop(SEGMENTED_PROP_VALUE, &value);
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
        wa-radio {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "appearance": "button",
            "value": retrace_dioxus::attribute(element.prop(SEGMENTED_PROP_ID)),
            "data-retrace-checked": retrace_dioxus::truthy(&element.prop(SEGMENTED_PROP_VALUE)),
            "disabled": !enabled,
            "aria-description": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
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
            {element.slot(retrace_core::SLOT_ICON).render()}
            {element.slot(retrace_core::SLOT_LABEL).render()}
        }
    }
}

/// Register the widget for each style in [`SEGMENTED_STYLES`], with `registration`, and install
/// what it is made of: `radio`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "radio");
    for style in SEGMENTED_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION,
            style,
            Arc::new(render_segmented),
        );
    }
}
