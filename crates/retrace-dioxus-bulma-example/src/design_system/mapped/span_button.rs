//! Span buttons: `<span>`s that report clicks on their content like buttons.
//!
//! Generated from the widget mapping `span_button.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `button` style `span`.
pub const BUTTON_STYLE_SPAN: &str = "span";

/// Every style that the widget is registered for.
pub const SPAN_BUTTON_STYLES: [&str; 1] = [BUTTON_STYLE_SPAN];

/// The property for the `tabindex` attribute of a span button: `0` makes it take the
/// focus, in its place in the tab order, and `-1` only when it is clicked.  Without
/// it, the button doesn't take the focus.
pub const SPAN_BUTTON_PROP_TABINDEX: &str = "tabindex";

/// Renders a button as a `<span>` that acts as a button (`role="button"`), with the
/// element's label slot as its content: the `span` style ([`BUTTON_STYLE_SPAN`]).
/// It is inline, like a word in a paragraph.  Its icon, badge, and description slots aren't shown.
///
/// The span button has no look of its own: it is a building block for button-like
/// elements with a look of their own, which its [`class`](retrace_dioxus::PROP_CLASS)
/// gives it, from the app's stylesheet.  The `<span>`'s class is the element's, and
/// `disabled` while the button is disabled.
///
/// The [`SPAN_BUTTON_PROP_TABINDEX`] property is the `<span>`'s `tabindex` attribute when
/// it is set: `0` makes the button take the focus, in its place in the tab order, and
/// `-1` only when it is clicked.  Without it, the button doesn't take the focus, so the
/// keyboard can't press it.
///
/// A click, or Enter or Space while it has the focus, reports a click, when the
/// application listens for clicks.  The button is disabled when its element isn't
/// enabled, or when the application doesn't listen for its clicks: it is then
/// `aria-disabled`, and ignores clicks.  It reports the focus coming and going when the
/// application listens for them, and takes the focus when the application asks it to.
pub fn render_span_button(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true)
        && element.listens_for(retrace_core::INPUT_CLICK);
    let on_click_when = enabled;
    let on_keydown_when = enabled;
    let on_click = element.clone();
    let on_keydown = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        span {
            "data-retrace-id": "{element.id()}",
            "role": "button",
            "aria-disabled": retrace_dioxus::attribute(if !enabled { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[element.prop(retrace_dioxus::PROP_CLASS), if !enabled { retrace_core::PropValue::from("disabled") } else { retrace_core::PropValue::Null }])),
            "tabindex": retrace_dioxus::attribute(retrace_dioxus::sum(&[element.prop(SPAN_BUTTON_PROP_TABINDEX), retrace_core::PropValue::from(0.0_f64)])),
            onclick: move |event: MouseEvent| {
                if on_click_when && on_click.listens_for(retrace_core::INPUT_CLICK) {
                    event.stop_propagation();
                    on_click.send_event(retrace_core::INPUT_CLICK);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                if !matches!(event.key().to_string().as_str(), " " | "Enter") {
                    return;
                }
                event.prevent_default();
                if on_keydown_when && on_keydown.listens_for(retrace_core::INPUT_CLICK) {
                    event.stop_propagation();
                    on_keydown.send_event(retrace_core::INPUT_CLICK);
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
            {element.slot(retrace_core::SLOT_LABEL).render()}
        }
    }
}

/// Register the widget for each style in [`SPAN_BUTTON_STYLES`], with `registration`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    for style in SPAN_BUTTON_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON,
            style,
            Arc::new(render_span_button),
        );
    }
}
