//! Tab groups: [`<wa-tab-group>`](https://webawesome.com/docs/components/tab-group)s.
//!
//! Generated from the widget mapping `tab_group.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `selection+` style `tabs`.
pub const SELECTION_GROUP_STYLE_TABS: &str = "tabs";

/// Every style that the widget is registered for.
pub const TAB_GROUP_STYLES: [&str; 1] = [SELECTION_GROUP_STYLE_TABS];

/// The property for which side of the group's content its tabs are on: `top` (the
/// default), `bottom`, `start`, or `end`.
pub const TAB_GROUP_PROP_PLACEMENT: &str = "placement";

/// The property for whether moving between a group's tabs with the arrow keys
/// selects them: `auto` (the default), or `manual`, when Enter or Space selects the
/// tab with the focus.
pub const TAB_GROUP_PROP_ACTIVATION: &str = "activation";

/// The property for whether the arrows that scroll a group's tabs, when they don't
/// fit, are hidden: a Boolean.
pub const TAB_GROUP_PROP_WITHOUT_SCROLL_CONTROLS: &str = "withoutScrollControls";

/// Renders a selection group as a `<wa-tab-group>`: a row of tabs, of which the user
/// picks one: the `tabs` style ([`SELECTION_GROUP_STYLE_TABS`]).  The group's options,
/// in its main slot, are its [tabs](crate::render_tab), in the same style.  The group
/// has no tab panels: what the selected tab shows is up to the application, which can
/// show it with a `select` on the selection, say.
///
/// The element's label, icon, and description slots aren't shown.  The
/// [`TAB_GROUP_PROP_PLACEMENT`], [`TAB_GROUP_PROP_ACTIVATION`], and
/// [`TAB_GROUP_PROP_WITHOUT_SCROLL_CONTROLS`] properties are passed on when they are set,
/// and the [`class`](retrace_dioxus::PROP_CLASS) is the `wa-tab-group`'s.  The group
/// shows the tab that the application selects, and its tabs report the user's changes.
pub fn render_tab_group(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-tab-group {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "placement": retrace_dioxus::attribute(element.prop(TAB_GROUP_PROP_PLACEMENT)),
            "activation": retrace_dioxus::attribute(element.prop(TAB_GROUP_PROP_ACTIVATION)),
            "without-scroll-controls": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(TAB_GROUP_PROP_WITHOUT_SCROLL_CONTROLS)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`TAB_GROUP_STYLES`], with `registration`, and install
/// what it is made of: `tab-group`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "tab-group");
    for style in TAB_GROUP_STYLES {
        registration.register(
            retrace_core::IFACE_SELECTION_GROUP,
            style,
            Arc::new(render_tab_group),
        );
    }
}
