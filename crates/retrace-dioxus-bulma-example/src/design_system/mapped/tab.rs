//! Tabs: the tabs of [Bulma's tabs](https://bulma.io/documentation/components/tabs/).
//!
//! Generated from the widget mapping `tab.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection` style `tabs`.
pub const SELECTION_STYLE_TABS: &str = "tabs";

/// Every style that the widget is registered for.
pub const TAB_STYLES: [&str; 1] = [SELECTION_STYLE_TABS];

/// The property `value` of a `selection` widget, passed on to the `class` attribute.
pub const TAB_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// Renders an option of a selection group as a tab of [tabs](crate::design_system::render_tabs):
/// an `<a>`, in a list item, that the user clicks to select it: the `tabs` style
/// ([`SELECTION_STYLE_TABS`]).  The tab is the selected one when its element's value is
/// `true`.  Its icon and label slots are the tab's label, and the text of its
/// description slot is its title, which assistive technologies read as its description
/// (and which shows as a tooltip): elements in the slot are left out.  Its help and
/// error slots aren't shown.  The [`class`](retrace_dioxus::PROP_CLASS) is the `<a>`'s.
///
/// Clicking the tab, or Space while it has the focus, selects it, rather than going
/// anywhere, and the tab reports that when the application listens for it.  It is
/// disabled when its element isn't enabled: it then has no `href`, is `aria-disabled`,
/// can't take the focus, and ignores clicks.  It reports the focus coming and going when
/// the application listens for them, and takes the focus when the application asks it
/// to.
pub fn render_tab(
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
    let on_keydown_when = enabled;
    let on_click = element.clone();
    let on_keydown = element.clone();
    let on_focus = element.clone();
    let on_blur = element.clone();
    rsx! {
        li {
            "class": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(TAB_PROP_VALUE)) { retrace_core::PropValue::from("is-active") } else { retrace_core::PropValue::Null }),
            a {
                "data-retrace-id": "{element.id()}",
                "role": "tab",
                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                "aria-disabled": retrace_dioxus::attribute(if !enabled { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                "aria-selected": retrace_dioxus::truthy(&element.prop(TAB_PROP_VALUE)),
                "title": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_DESCRIPTION)),
                "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
                onclick: move |event: MouseEvent| {
                    event.prevent_default();
                    let checked = true;
                    let value = retrace_core::PropValue::from(checked);
                    on_click.set_user_prop(TAB_PROP_VALUE, &value);
                    if on_click_when && on_click.listens_for(retrace_core::INPUT_VALUE) {
                        event.stop_propagation();
                        on_click.send_value(retrace_core::INPUT_VALUE, &value);
                    }
                },
                onkeydown: move |event: KeyboardEvent| {
                    if !matches!(event.key().to_string().as_str(), " ") {
                        return;
                    }
                    event.prevent_default();
                    let checked = true;
                    let value = retrace_core::PropValue::from(checked);
                    on_keydown.set_user_prop(TAB_PROP_VALUE, &value);
                    if on_keydown_when && on_keydown.listens_for(retrace_core::INPUT_VALUE) {
                        event.stop_propagation();
                        on_keydown.send_value(retrace_core::INPUT_VALUE, &value);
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
                {element.slot(retrace_core::SLOT_ICON).render()}
                if !element.slot(retrace_core::SLOT_LABEL).is_empty() {
                    span {
                        {element.slot(retrace_core::SLOT_LABEL).render()}
                    }
                }
            }
        }
    }
}

/// Register the widget for each style in [`TAB_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/tabs.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/tabs.scss");
    for style in TAB_STYLES {
        registration.register(retrace_core::IFACE_SELECTION, style, Arc::new(render_tab));
    }
}
