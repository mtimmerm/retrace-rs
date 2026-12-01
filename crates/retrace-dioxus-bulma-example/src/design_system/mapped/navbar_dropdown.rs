//! Navbar dropdowns: the dropdown menus of [Bulma's navbar](https://bulma.io/documentation/components/navbar/)s.
//!
//! Generated from the widget mapping `navbar_dropdown.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander` style `navbar`.
pub const EXPANDER_STYLE_NAVBAR: &str = "navbar";

/// Every style that the widget is registered for.
pub const NAVBAR_DROPDOWN_STYLES: [&str; 1] = [EXPANDER_STYLE_NAVBAR];

/// The property `expanded` of a `expander` widget, passed on to the `class` attribute.
pub const NAVBAR_DROPDOWN_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;

/// The property for whether a dropdown lines up with its link's right side: a Boolean.
pub const NAVBAR_DROPDOWN_PROP_RIGHT: &str = "right";

/// Renders an expander as a dropdown menu of a [navbar](crate::design_system::render_navbar):
/// an item with Bulma's `has-dropdown` class, whose link, the element's label slot, the
/// user clicks to expand or collapse it, and whose dropdown, below it, is its main slot,
/// shown while it is expanded: the `navbar` style ([`EXPANDER_STYLE_NAVBAR`]).  The
/// dropdown's items are usually [links](crate::design_system::render_navbar_link).  The
/// description slot isn't shown.
///
/// The [`NAVBAR_DROPDOWN_PROP_RIGHT`] property is Bulma's class for it, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the item's.
///
/// Clicking the link, or Space while it has the focus, reports the user's expanding or
/// collapsing the dropdown, when the application listens for them.  It is disabled when
/// its element isn't enabled.  It reports the focus coming and going when the
/// application listens for them, and takes the focus when the application asks it to.
pub fn render_navbar_dropdown(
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
    let on_click_when = enabled;
    let on_click_value = retrace_core::PropValue::clone_static(&retrace_core::PropValue::from(
        !retrace_dioxus::truthy(&element.prop(NAVBAR_DROPDOWN_PROP_EXPANDED)),
    ));
    let on_keydown_when = enabled;
    let on_keydown_value = retrace_core::PropValue::clone_static(&retrace_core::PropValue::from(
        !retrace_dioxus::truthy(&element.prop(NAVBAR_DROPDOWN_PROP_EXPANDED)),
    ));
    let on_click = element.clone();
    let on_keydown = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("navbar-item"), retrace_core::PropValue::from("has-dropdown"), if retrace_dioxus::truthy(&element.prop(NAVBAR_DROPDOWN_PROP_EXPANDED)) { retrace_core::PropValue::from("is-active") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            a {
                "data-retrace-id": "{element.id()}",
                "role": "button",
                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                "aria-disabled": retrace_dioxus::attribute(if !enabled { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                "class": "navbar-link",
                "aria-expanded": retrace_dioxus::truthy(&element.prop(NAVBAR_DROPDOWN_PROP_EXPANDED)),
                onclick: move |event: MouseEvent| {
                    event.prevent_default();
                    let value = on_click_value.clone();
                    let checked = retrace_dioxus::truthy(&value);
                    on_click.set_user_prop(NAVBAR_DROPDOWN_PROP_EXPANDED, &value);
                    let input = if checked { retrace_core::INPUT_EXPAND } else { retrace_core::INPUT_COLLAPSE };
                    if on_click_when && on_click.listens_for(input) {
                        event.stop_propagation();
                        on_click.send_event(input);
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    if !matches!(event.key().to_string().as_str(), " ") {
                        return;
                    }
                    event.prevent_default();
                    let value = on_keydown_value.clone();
                    let checked = retrace_dioxus::truthy(&value);
                    on_keydown.set_user_prop(NAVBAR_DROPDOWN_PROP_EXPANDED, &value);
                    let input = if checked { retrace_core::INPUT_EXPAND } else { retrace_core::INPUT_COLLAPSE };
                    if on_keydown_when && on_keydown.listens_for(input) {
                        event.stop_propagation();
                        on_keydown.send_event(input);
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
            div {
                "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("navbar-dropdown"), if retrace_dioxus::truthy(&element.prop(NAVBAR_DROPDOWN_PROP_RIGHT)) { retrace_core::PropValue::from("is-right") } else { retrace_core::PropValue::Null }])),
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`NAVBAR_DROPDOWN_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/navbar.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/navbar.scss");
    for style in NAVBAR_DROPDOWN_STYLES {
        registration.register(
            retrace_core::IFACE_EXPANDER,
            style,
            Arc::new(render_navbar_dropdown),
        );
    }
}
