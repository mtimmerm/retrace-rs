//! Tabs: [`<wa-tab>`](https://webawesome.com/docs/components/tab)s.
//!
//! Generated from the widget mapping `tab.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection` style `tabs`.
pub const SELECTION_STYLE_TABS: &str = "tabs";

/// Every style that the widget is registered for.
pub const TAB_STYLES: [&str; 1] = [SELECTION_STYLE_TABS];

/// The property `id` of a `selection` widget, passed on to the `panel` attribute.
pub const TAB_PROP_ID: &str = retrace_core::PROP_ID;

/// The property `value` of a `selection` widget, passed on to the `active` attribute.
pub const TAB_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// Renders an option of a selection group as a `<wa-tab>`, in a
/// [`<wa-tab-group>`](crate::render_tab_group): the `tabs` style
/// ([`SELECTION_STYLE_TABS`]).
///
/// The tab is the selected one when its element's value is `true`, and its group shows
/// it as selected.  The element's icon and label slots are the tab's label.  Its
/// description, help, and error slots aren't shown.  The tab's panel name, which the
/// group reports which tab was selected by, is its element's ID.  The
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-tab`'s.
///
/// The tab reports the user's selecting it, and the group's deselecting it, when the
/// application listens for them: the group reports that, and the application's own
/// changes, with events that Dioxus can't listen for, so the crate's script reports
/// the user's through the presenter's [DOM event channel](retrace_dioxus::dom_events).
/// The widget marks the `<wa-tab>` with whether its element is selected, so that the
/// script can tell them apart.  It is disabled when its element isn't enabled.  It
/// reports the focus coming and going when the application listens for them, and takes
/// the focus when the application asks it to.
pub fn render_tab(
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
        element.set_user_prop(TAB_PROP_VALUE, &value);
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
        wa-tab {
            "data-retrace-id": "{element.id()}",
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "slot": "nav",
            "panel": retrace_dioxus::attribute(element.prop(TAB_PROP_ID)),
            "active": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(TAB_PROP_VALUE)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            "data-retrace-checked": retrace_dioxus::truthy(&element.prop(TAB_PROP_VALUE)),
            "disabled": !enabled,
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

/// Register the widget for each style in [`TAB_STYLES`], with `registration`, and install
/// what it is made of: `tab`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "tab");
    for style in TAB_STYLES {
        registration.register(retrace_core::IFACE_SELECTION, style, Arc::new(render_tab));
    }
}
