//! Scrollers: [`<wa-scroller>`](https://webawesome.com/docs/components/scroller).
//!
//! Generated from the widget mapping `scroller.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `scroller`.
pub const CONTAINER_STYLE_SCROLLER: &str = "scroller";

/// Every style that the widget is registered for.
pub const SCROLLER_STYLES: [&str; 1] = [CONTAINER_STYLE_SCROLLER];

/// The property for the direction a scroller scrolls in: `horizontal` (the default)
/// or `vertical`.
pub const SCROLLER_PROP_ORIENTATION: &str = "orientation";

/// The property for whether a scroller's scrollbar is hidden: a Boolean.
pub const SCROLLER_PROP_WITHOUT_SCROLLBAR: &str = "withoutScrollbar";

/// The property for whether a scroller's shadows, which show that there is more to
/// scroll to, are hidden: a Boolean.
pub const SCROLLER_PROP_WITHOUT_SHADOW: &str = "withoutShadow";

/// Renders a scroller as a `<wa-scroller>`: content that overflows, in an accessible
/// container that scrolls, with shadows at the edges where there is more to see.  The
/// element's main slot is the content.
///
/// The [`SCROLLER_PROP_ORIENTATION`], [`SCROLLER_PROP_WITHOUT_SCROLLBAR`], and
/// [`SCROLLER_PROP_WITHOUT_SHADOW`] properties are passed on when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-scroller`'s.  A scroller scrolls
/// when its content is bigger than the scroller: in a vertical scroller, that takes a
/// height, from the app's CSS, say.
pub fn render_scroller(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-scroller {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "orientation": retrace_dioxus::attribute(element.prop(SCROLLER_PROP_ORIENTATION)),
            "without-scrollbar": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(SCROLLER_PROP_WITHOUT_SCROLLBAR)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            "without-shadow": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(SCROLLER_PROP_WITHOUT_SHADOW)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`SCROLLER_STYLES`], with `registration`, and install
/// what it is made of: `scroller`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "scroller");
    for style in SCROLLER_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_scroller),
        );
    }
}
