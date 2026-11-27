//! Animations: [`<wa-animation>`](https://webawesome.com/docs/components/animation).
//!
//! Generated from the widget mapping `animation.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `container` style `animation`.
pub const CONTAINER_STYLE_ANIMATION: &str = "animation";

/// Every style that the widget is registered for.
pub const ANIMATION_STYLES: [&str; 1] = [CONTAINER_STYLE_ANIMATION];

/// The property for the name of the animation: one of Web Awesome's nearly 100, like
/// `bounce`, `fadeIn`, `pulse`, or `shakeX`.  See
/// [the animations](https://webawesome.com/docs/components/animation).
pub const ANIMATION_PROP_NAME: &str = "name";

/// The property for whether the animation plays: a Boolean.  It is paused unless
/// this is `true`.  An animation that finishes stops playing, but the property stays
/// `true`: to play it again, set it to `false`, and then to `true` again in a later
/// build.
pub const ANIMATION_PROP_PLAY: &str = "play";

/// The property for the number of milliseconds before the animation starts: 0 by default.
pub const ANIMATION_PROP_DELAY: &str = "delay";

/// The property for the direction of playback, and what happens at the end of each
/// iteration: `normal` (the default), `reverse`, `alternate`, or
/// `alternate-reverse`, as for CSS `animation-direction`.
pub const ANIMATION_PROP_DIRECTION: &str = "direction";

/// The property for the number of milliseconds each iteration takes: 1000 by default.
pub const ANIMATION_PROP_DURATION: &str = "duration";

/// The property for the easing function: one of Web Awesome's, or a CSS easing
/// function like `cubic-bezier(0, 1, .76, 1.14)`.  `linear` by default.
pub const ANIMATION_PROP_EASING: &str = "easing";

/// The property for the number of milliseconds after the animation ends: 0 by default.
pub const ANIMATION_PROP_END_DELAY: &str = "endDelay";

/// The property for how the animation styles its content before and after it plays:
/// `auto` (the default), `none`, `forwards`, `backwards`, or `both`, as for CSS
/// `animation-fill-mode`.
pub const ANIMATION_PROP_FILL: &str = "fill";

/// The property for the number of iterations before the animation finishes.  Unless
/// it is set, the animation loops forever.
pub const ANIMATION_PROP_ITERATIONS: &str = "iterations";

/// The property for the point in the iteration that the animation starts at, usually
/// from 0 (the start, the default) to 1 (the end).
pub const ANIMATION_PROP_ITERATION_START: &str = "iterationStart";

/// The property for the speed the animation plays at: 1 (the default) is normal,
/// 2 twice as fast, and a negative rate plays it backwards.  It can change without
/// restarting the animation.
pub const ANIMATION_PROP_PLAYBACK_RATE: &str = "playbackRate";

/// Renders an animation as a `<wa-animation>`, which animates its content with one of
/// Web Awesome's animations, named by the [`ANIMATION_PROP_NAME`] property.  The
/// element's main slot is the content: the animation animates its first HTML element,
/// so the content should be a single element, like a container, rather than text.
///
/// Its [`ANIMATION_PROP_NAME`], [`ANIMATION_PROP_PLAY`], [`ANIMATION_PROP_DELAY`],
/// [`ANIMATION_PROP_DIRECTION`], [`ANIMATION_PROP_DURATION`], [`ANIMATION_PROP_EASING`],
/// [`ANIMATION_PROP_END_DELAY`], [`ANIMATION_PROP_FILL`], [`ANIMATION_PROP_ITERATIONS`],
/// [`ANIMATION_PROP_ITERATION_START`], and [`ANIMATION_PROP_PLAYBACK_RATE`] properties
/// are passed on when they are set, and its [`class`](retrace_dioxus::PROP_CLASS) is the
/// `wa-animation`'s.
pub fn render_animation(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-animation {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "name": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_NAME)),
            "play": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(ANIMATION_PROP_PLAY)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
            "delay": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_DELAY)),
            "direction": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_DIRECTION)),
            "duration": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_DURATION)),
            "easing": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_EASING)),
            "end-delay": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_END_DELAY)),
            "fill": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_FILL)),
            "iterations": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_ITERATIONS)),
            "iteration-start": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_ITERATION_START)),
            "playback-rate": retrace_dioxus::attribute(element.prop(ANIMATION_PROP_PLAYBACK_RATE)),
            {element.slot(retrace_core::SLOT_MAIN).render()}
        }
    }
}

/// Register the widget for each style in [`ANIMATION_STYLES`], with `registration`, and install
/// what it is made of: `animation`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "animation");
    for style in ANIMATION_STYLES {
        registration.register(
            retrace_core::IFACE_CONTAINER,
            style,
            Arc::new(render_animation),
        );
    }
}
