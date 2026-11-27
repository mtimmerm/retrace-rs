//! Tests of the animation, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    ANIMATION_PROP_DELAY, ANIMATION_PROP_DIRECTION, ANIMATION_PROP_DURATION, ANIMATION_PROP_EASING,
    ANIMATION_PROP_END_DELAY, ANIMATION_PROP_FILL, ANIMATION_PROP_ITERATION_START,
    ANIMATION_PROP_ITERATIONS, ANIMATION_PROP_NAME, ANIMATION_PROP_PLAY,
    ANIMATION_PROP_PLAYBACK_RATE, CONTAINER_STYLE_ANIMATION,
};

mod common;
use common::render;

#[test]
fn an_animation_is_a_wa_animation_of_its_content() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let animation = ds.container(site, CONTAINER_STYLE_ANIMATION);
        animation.set_prop(ANIMATION_PROP_NAME, "bounce".into());
        animation.set_prop(ANIMATION_PROP_PLAY, true.into());
        ds.container(animation.content(), "row")
            .content()
            .text("Hi");
    });
    assert!(
        html.contains("<wa-animation name=\"bounce\" play=\"\"><div class=\"retrace-container"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn an_animations_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let animation = ds.container(site, CONTAINER_STYLE_ANIMATION);
        animation.set_prop(PROP_CLASS, "wiggle".into());
        animation.set_prop(ANIMATION_PROP_NAME, "shakeX".into());
        animation.set_prop(ANIMATION_PROP_PLAY, false.into());
        animation.set_prop(ANIMATION_PROP_DELAY, 100.into());
        animation.set_prop(ANIMATION_PROP_DIRECTION, "alternate".into());
        animation.set_prop(ANIMATION_PROP_DURATION, 500.into());
        animation.set_prop(ANIMATION_PROP_EASING, "ease-in".into());
        animation.set_prop(ANIMATION_PROP_END_DELAY, 50.into());
        animation.set_prop(ANIMATION_PROP_FILL, "both".into());
        animation.set_prop(ANIMATION_PROP_ITERATIONS, 3.into());
        animation.set_prop(ANIMATION_PROP_ITERATION_START, 0.5.into());
        animation.set_prop(ANIMATION_PROP_PLAYBACK_RATE, 2.into());
        animation.content().text("x");
    });
    // A Boolean that is false leaves its attribute out.
    assert!(
        html.contains(
            "<wa-animation class=\"wiggle\" name=\"shakeX\" delay=\"100\" \
             direction=\"alternate\" duration=\"500\" easing=\"ease-in\" end-delay=\"50\" \
             fill=\"both\" iterations=\"3\" iteration-start=\"0.5\" playback-rate=\"2\">x\
             </wa-animation>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
