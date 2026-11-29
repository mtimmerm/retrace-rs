//! Tabs: [Bulma's tabs](https://bulma.io/documentation/components/tabs/).
//!
//! Generated from the widget mapping `tabs.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection+` style `tabs`.
pub const SELECTION_GROUP_STYLE_TABS: &str = "tabs";

/// Every style that the widget is registered for.
pub const TABS_STYLES: [&str; 1] = [SELECTION_GROUP_STYLE_TABS];

/// The property for how tabs look: `line` (the default), a line under them, `boxed`,
/// `toggle`, joined buttons, or `toggle-rounded`, with rounded ends.
pub const TABS_PROP_LOOK: &str = "look";

/// The property for where tabs are: `left` (the default), `centered`, or `right`.
pub const TABS_PROP_ALIGNMENT: &str = "alignment";

/// The property for the tabs' size: `small`, `normal` (the default), `medium`, or
/// `large`.
pub const TABS_PROP_SIZE: &str = "size";

/// The property for whether tabs take the whole width, sharing it: a Boolean.
pub const TABS_PROP_FULL_WIDTH: &str = "fullWidth";

/// Renders a selection group as Bulma's `tabs`: a row of [tabs](crate::design_system::render_tab),
/// its options, in the same style, of which the user picks one: the `tabs` style
/// ([`SELECTION_GROUP_STYLE_TABS`]).  The tabs have no panels: what the selected tab
/// shows is up to the application, which can show it with a `select` on the selection,
/// say.
///
/// The element's label slot's text is the tabs' `aria-label`, which assistive
/// technologies read as what they are; its icon and description slots aren't shown.
/// The [`TABS_PROP_LOOK`], [`TABS_PROP_ALIGNMENT`], [`TABS_PROP_SIZE`], and
/// [`TABS_PROP_FULL_WIDTH`] properties are Bulma's classes for them, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s.
pub fn render_tabs(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("tabs"), match retrace_dioxus::text_of(&element.prop(TABS_PROP_LOOK)).as_deref() { Some("boxed") => retrace_core::PropValue::from("is-boxed"), Some("toggle") => retrace_core::PropValue::from("is-toggle"), Some("toggle-rounded") => retrace_core::PropValue::from("is-toggle is-toggle-rounded"), _ => retrace_core::PropValue::Null }, match retrace_dioxus::text_of(&element.prop(TABS_PROP_ALIGNMENT)).as_deref() { Some("centered") => retrace_core::PropValue::from("is-centered"), Some("right") => retrace_core::PropValue::from("is-right"), _ => retrace_core::PropValue::Null }, match retrace_dioxus::text_of(&element.prop(TABS_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(TABS_PROP_FULL_WIDTH)) { retrace_core::PropValue::from("is-fullwidth") } else { retrace_core::PropValue::Null }, element.prop(retrace_dioxus::PROP_CLASS)])),
            ul {
                "role": "tablist",
                "aria-label": retrace_dioxus::attribute(retrace_dioxus::slot_value(&element, retrace_core::SLOT_LABEL)),
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`TABS_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/tabs.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/tabs.scss");
    for style in TABS_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION_GROUP,
            style,
            Arc::new(render_tabs),
        );
    }
}
