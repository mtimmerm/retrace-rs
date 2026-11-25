//! Animations: `<wa-animation>`, in the `container` style `animation`.
//!
//! A box animated with the chosen animation, which plays while it is switched on.  The
//! demo needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus::PROP_STYLE;
use retrace_dioxus_webawesome::{
    ANIMATION_PROP_DURATION, ANIMATION_PROP_ITERATIONS, ANIMATION_PROP_NAME, ANIMATION_PROP_PLAY,
    CONTAINER_STYLE_ANIMATION,
};

use crate::common::GalleryDS;

/// Some of Web Awesome's animations.
const NAMES: [&str; 8] = [
    "bounce",
    "pulse",
    "shakeX",
    "tada",
    "wobble",
    "heartBeat",
    "flip",
    "rubberBand",
];

pub struct AnimationDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl AnimationDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for AnimationDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "An animation animates its content with one of Web Awesome's animations, \
             named by its name property.",
        );
        let showcase = ds.section(column.next(), "The animation");

        let props = ds.section(column.next(), "Properties");
        let name = ds.choice_field(props.next(), "name", "Name", &NAMES, "bounce");
        let row = ds.row(props.next(), 16.0);
        let duration = ds.number_field(
            row.next(),
            "duration",
            "Duration (ms)",
            100.0,
            5000.0,
            1000.0,
        );
        let play = ds.checkbox_field(row.next(), "play", "Play", true);
        let forever = ds.checkbox_field(row.next(), "forever", "Repeat forever", true);

        let animation = ds.container(showcase.next(), CONTAINER_STYLE_ANIMATION);
        animation.set_str(
            ANIMATION_PROP_NAME,
            name.first_chosen(&NAMES).unwrap_or("bounce"),
        );
        animation.set_number(ANIMATION_PROP_DURATION, duration.value());
        animation.set_bool(ANIMATION_PROP_PLAY, play.value() == Some(true));
        if forever.value() == Some(true) {
            animation.set_str(ANIMATION_PROP_ITERATIONS, "Infinity");
        } else {
            animation.set_number(ANIMATION_PROP_ITERATIONS, 1.0);
        }
        // The animation animates its first HTML element, so its content is one
        // container, rather than text.
        let shape = ds.container(animation.content(), "div");
        shape.init_str(
            PROP_STYLE,
            "width: 6rem; height: 6rem; border-radius: var(--wa-border-radius-l); \
             background: var(--wa-color-brand-fill-loud)",
        );
    }
}
