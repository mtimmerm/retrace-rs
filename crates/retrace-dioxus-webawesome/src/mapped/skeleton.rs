//! Skeletons: [`<wa-skeleton>`](https://webawesome.com/docs/components/skeleton).
//!
//! Generated from the widget mapping `skeleton.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `display` style `skeleton`.
pub const DISPLAY_STYLE_SKELETON: &str = "skeleton";

/// Every style that the widget is registered for.
pub const SKELETON_STYLES: [&str; 1] = [DISPLAY_STYLE_SKELETON];

/// The property for the effect that shows a skeleton is loading: `none` (the
/// default), `pulse`, or `sheen`.
pub const SKELETON_PROP_EFFECT: &str = "effect";

/// Renders a skeleton as a `<wa-skeleton>`: a placeholder shape where content will appear
/// once it has loaded.  It fills the width it's offered, and is at least 1rem high; the
/// app's CSS can give it another size or shape, through its
/// [`class`](retrace_dioxus::PROP_CLASS), which is the `wa-skeleton`'s.
///
/// Its [`SKELETON_PROP_EFFECT`] property is passed on when it is set.
pub fn render_skeleton(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-skeleton {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "effect": retrace_dioxus::attribute(element.prop(SKELETON_PROP_EFFECT)),
        }
    }
}

/// Register the widget for each style in [`SKELETON_STYLES`], with `registration`, and install
/// what it is made of: `skeleton`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "skeleton");
    for style in SKELETON_STYLES {
        registration.register(
            retrace_core::IFACE_DISPLAY,
            style,
            Arc::new(render_skeleton),
        );
    }
}
