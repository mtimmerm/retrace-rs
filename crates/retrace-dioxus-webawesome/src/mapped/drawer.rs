//! Drawers: [`<wa-drawer>`](https://webawesome.com/docs/components/drawer).
//!
//! Generated from the widget mapping `drawer.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `expander` style `drawer`.
pub const EXPANDER_STYLE_DRAWER: &str = "drawer";

/// Every style that the widget is registered for.
pub const DRAWER_STYLES: [&str; 1] = [EXPANDER_STYLE_DRAWER];

/// The property `expanded` of a `expander` widget.
pub const DRAWER_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;

/// The property for the side of the window that a drawer slides in from: `top`,
/// `end` (the default), `bottom`, or `start`.
pub const DRAWER_PROP_PLACEMENT: &str = "placement";

/// Renders an expander as a `<wa-drawer>`: a panel that slides in over the app from a side of the window, which shows the expander's content
/// while it is expanded: the `drawer` style ([`EXPANDER_STYLE_DRAWER`]).
///
/// The drawer is only rendered while its element's
/// [`expanded`](retrace_core::PROP_EXPANDED) property is `true`: nothing at all is
/// rendered while it is collapsed.  Its main slot is the content, and its label and
/// description slots aren't shown: the drawer has no header.
/// The [`DRAWER_PROP_PLACEMENT`] property is passed on when it is set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-drawer`'s.
///
/// The drawer is only opened and closed by the application, by expanding and
/// collapsing it.  The user can't close it: the crate's script cancels the requests to
/// close it that `<wa-drawer>` makes when the user presses Escape, say, and the drawer
/// shakes instead.
pub fn render_drawer(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        if retrace_dioxus::truthy(&element.prop(DRAWER_PROP_EXPANDED)) {
            wa-drawer {
                "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
                "open": true,
                "without-header": "",
                "placement": retrace_dioxus::attribute(element.prop(DRAWER_PROP_PLACEMENT)),
                {element.slot(retrace_core::SLOT_MAIN).render()}
            }
        }
    }
}

/// Register the widget for each style in [`DRAWER_STYLES`], with `registration`, and install
/// what it is made of: `drawer`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "drawer");
    for style in DRAWER_STYLES {
        registration.register(retrace_core::IFACE_EXPANDER, style, Arc::new(render_drawer));
    }
}
