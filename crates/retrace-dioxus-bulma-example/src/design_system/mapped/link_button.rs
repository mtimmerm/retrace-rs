//! Link buttons: `<a>`s that act as buttons, and look like links.
//!
//! Generated from the widget mapping `link_button.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The values of the first part of a `button` style, after `link-`, separated from the others by `-`.
pub const LINK_BUTTON_SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The `button` style `link-small`.
pub const BUTTON_STYLE_LINK_SMALL: &str = "link-small";

/// The `button` style `link-normal`.
pub const BUTTON_STYLE_LINK_NORMAL: &str = "link-normal";

/// The `button` style `link-medium`.
pub const BUTTON_STYLE_LINK_MEDIUM: &str = "link-medium";

/// The `button` style `link-large`.
pub const BUTTON_STYLE_LINK_LARGE: &str = "link-large";

/// Every style that the widget is registered for.
pub const LINK_BUTTON_STYLES: [&str; 4] = [
    BUTTON_STYLE_LINK_SMALL,
    BUTTON_STYLE_LINK_NORMAL,
    BUTTON_STYLE_LINK_MEDIUM,
    BUTTON_STYLE_LINK_LARGE,
];

/// The property for whether a link button shows a spinner, instead of its content: a
/// Boolean.
pub const LINK_BUTTON_PROP_LOADING: &str = "loading";

/// Renders a button as an `<a>` that acts as a button (`role="button"`), in Bulma's link
/// color: the style is `link` and the button's size, separated by a hyphen, as in
/// `link-normal` ([`BUTTON_STYLE_LINK_NORMAL`]): see [`LINK_BUTTON_STYLES`].  The sizes
/// are those of Bulma's [buttons](crate::design_system::render_button).
///
/// The button shows its icon slot, in Bulma's `icon` box, and then its label slot; its
/// badge and description slots aren't shown.  While its
/// [`loading`](LINK_BUTTON_PROP_LOADING) property is set, it shows Bulma's loader
/// instead.  The look is the app's `link_button.scss`, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<a>`'s.
///
/// A click, or Space while it has the focus, reports a click, rather than going
/// anywhere: its `href` is an inert `#`, which makes it behave like a link (taking the
/// focus, and clicked by Enter), but clicking it doesn't follow it.  The button is
/// disabled when its element isn't enabled, or when the application doesn't listen for
/// its clicks: it then has no `href`, is `aria-disabled`, can't take the focus, and
/// ignores clicks.  It reports the focus coming and going when the application listens
/// for them, and takes the focus when the application asks it to.
pub fn render_link_button(
    _iface: &str,
    style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    retrace_dioxus::take_focus_on_request(&element);
    let mut parts = style.split('-').skip(1);
    let sizes = match parts.next().unwrap_or_default() {
        "small" => "is-small",
        "normal" => "is-normal",
        "medium" => "is-medium",
        "large" => "is-large",
        other => other,
    };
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
        a {
            "data-retrace-id": "{element.id()}",
            "role": "button",
            "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
            "aria-disabled": retrace_dioxus::attribute(if !enabled { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-link-button"), retrace_core::PropValue::from(sizes), if retrace_dioxus::truthy(&element.prop(LINK_BUTTON_PROP_LOADING)) { retrace_core::PropValue::from("is-loading") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            onclick: move |event: MouseEvent| {
                event.prevent_default();
                if on_click_when && on_click.listens_for(retrace_core::INPUT_CLICK) {
                    event.stop_propagation();
                    on_click.send_event(retrace_core::INPUT_CLICK);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                if event.key().to_string() != " " {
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
            if !element.slot(retrace_core::SLOT_ICON).is_empty() {
                span {
                    "class": "icon",
                    {element.slot(retrace_core::SLOT_ICON).render()}
                }
            }
            if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                span {
                    {element.slot(retrace_core::SLOT_LABEL).render()}
                }
            }
        }
    }
}

/// Register the widget for each style in [`LINK_BUTTON_STYLES`], with `registration`, and install
/// what it is made of: `link_button.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "link_button.scss");
    for style in LINK_BUTTON_STYLES {
        registration.register(
            retrace_core::IFACE_BUTTON,
            style,
            Arc::new(render_link_button),
        );
    }
}
