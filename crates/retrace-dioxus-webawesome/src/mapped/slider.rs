//! Sliders: [`<wa-slider>`](https://webawesome.com/docs/components/slider).
//!
//! Generated from the widget mapping `slider.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `numberInput` style `slider`.
pub const NUMBER_INPUT_STYLE_SLIDER: &str = "slider";

/// Every style that the widget is registered for.
pub const SLIDER_STYLES: [&str; 1] = [NUMBER_INPUT_STYLE_SLIDER];

/// The property `value` of a `numberInput` widget, passed on to the `value` attribute.
pub const SLIDER_PROP_VALUE: &str = retrace::PROP_VALUE;

/// The property `minValue` of a `numberInput` widget, passed on to the `min` attribute.
pub const SLIDER_PROP_MIN_VALUE: &str = retrace::PROP_MIN_VALUE;

/// The property `maxValue` of a `numberInput` widget, passed on to the `max` attribute.
pub const SLIDER_PROP_MAX_VALUE: &str = retrace::PROP_MAX_VALUE;

/// The property for the amount a slider steps by: 1 by default.
pub const SLIDER_PROP_STEP: &str = "step";

/// The property for a slider's size: `xs`, `s`, `m` (the default), `l`, or `xl`.
pub const SLIDER_PROP_SIZE: &str = "size";

/// The property for a slider's orientation: `horizontal` (the default) or
/// `vertical`.
pub const SLIDER_PROP_ORIENTATION: &str = "orientation";

/// The property for whether a slider shows a marker at each step: a Boolean.
pub const SLIDER_PROP_WITH_MARKERS: &str = "withMarkers";

/// The property for whether a slider shows its value in a tooltip while it is
/// dragged or has the focus: a Boolean.
pub const SLIDER_PROP_WITH_TOOLTIP: &str = "withTooltip";

/// Renders a number input as a `<wa-slider>`: a number picked by dragging a thumb along
/// a track, from its element's minimum value to its maximum.
///
/// The element's label slot is the slider's label, and its help and error slots are its
/// hint, the error after the help.  The description and placeholder slots aren't shown.
/// The [`SLIDER_PROP_STEP`], [`SLIDER_PROP_SIZE`], [`SLIDER_PROP_ORIENTATION`],
/// [`SLIDER_PROP_WITH_MARKERS`], and [`SLIDER_PROP_WITH_TOOLTIP`] properties are passed
/// on when they are set, and the [`class`](retrace_dioxus::PROP_CLASS) is the
/// `wa-slider`'s.
///
/// The slider shows its element's value, and reports the user's changes to it as they
/// drag, when the application listens for them: the crate's script reports them
/// through the presenter's [DOM event channel](retrace_dioxus::dom_events), since
/// Dioxus can't read them.  It is disabled when its element isn't
/// enabled.  It reports the focus coming and going when the application listens for
/// them, and takes the focus when the application asks it to.
pub fn render_slider(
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
        element.set_user_prop(SLIDER_PROP_VALUE, &value);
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
        wa-slider {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "value": retrace_dioxus::attribute(element.prop(SLIDER_PROP_VALUE)),
            "min": retrace_dioxus::attribute(element.prop(SLIDER_PROP_MIN_VALUE)),
            "max": retrace_dioxus::attribute(element.prop(SLIDER_PROP_MAX_VALUE)),
            "step": retrace_dioxus::attribute(element.prop(SLIDER_PROP_STEP)),
            "disabled": !enabled,
            "size": retrace_dioxus::attribute(element.prop(SLIDER_PROP_SIZE)),
            "orientation": retrace_dioxus::attribute(element.prop(SLIDER_PROP_ORIENTATION)),
            "with-markers": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(SLIDER_PROP_WITH_MARKERS)) { retrace::PropValue::from("") } else { retrace::PropValue::Null }),
            "with-tooltip": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(SLIDER_PROP_WITH_TOOLTIP)) { retrace::PropValue::from("") } else { retrace::PropValue::Null }),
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

/// Register the widget for each style in [`SLIDER_STYLES`], with `registration`, and install
/// what it is made of: `slider`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "slider");
    for style in SLIDER_STYLES {
        registration.register(retrace::IFACE_NUMBER_INPUT, style, Arc::new(render_slider));
    }
}
