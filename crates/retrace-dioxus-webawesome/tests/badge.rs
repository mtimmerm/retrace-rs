//! Tests of the badge, rendered to HTML with `dioxus-ssr`.

use retrace::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    BADGE_PROP_APPEARANCE, BADGE_PROP_ATTENTION, BADGE_PROP_PILL, BADGE_SIZES, BADGE_SLOT_END,
    BADGE_SLOT_START, BADGE_STYLES, BADGE_VARIANTS, CONTAINER_STYLE_BADGE_SUCCESS_L,
};

mod common;
use common::render;

#[test]
fn a_badge_is_a_wa_badge_of_its_variant_in_its_size() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let badge = ds.container(site, CONTAINER_STYLE_BADGE_SUCCESS_L);
        badge.content().text("12");
    });
    assert!(
        html.contains(
            "<wa-badge variant=\"success\" style=\"font-size: var(--wa-font-size-l);\">12\
             </wa-badge>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_badges_start_and_end_are_around_its_content_only_when_there_are_any() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let badge = ds.container(site, CONTAINER_STYLE_BADGE_SUCCESS_L);
        badge.slot(BADGE_SLOT_START).text("+");
        badge.content().text("New");
    });
    assert!(
        html.contains("><span slot=\"start\">+</span>New</wa-badge>"),
        "{html}"
    );
    assert!(!html.contains("slot=\"end\""), "{html}");
    let ds = StandardElementDS::new();
    let (html, _) = render(move |site| {
        let badge = ds.container(site, CONTAINER_STYLE_BADGE_SUCCESS_L);
        badge.slot(BADGE_SLOT_END).text("!");
        badge.content().text("New");
    });
    assert!(
        html.contains(">New<span slot=\"end\">!</span></wa-badge>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_badges_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let badge = ds.container(site, CONTAINER_STYLE_BADGE_SUCCESS_L);
        badge.set_prop(PROP_CLASS, "count".into());
        badge.set_prop(BADGE_PROP_APPEARANCE, "outlined".into());
        badge.set_prop(BADGE_PROP_PILL, true.into());
        badge.set_prop(BADGE_PROP_ATTENTION, "pulse".into());
        badge.content().text("3");
    });
    assert!(
        html.contains(
            "<wa-badge class=\"count\" variant=\"success\" \
             style=\"font-size: var(--wa-font-size-l);\" appearance=\"outlined\" pill=\"\" \
             attention=\"pulse\">3</wa-badge>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn every_badge_style_is_registered() {
    assert_eq!(BADGE_STYLES.len(), BADGE_VARIANTS.len() * BADGE_SIZES.len());
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let row = ds.container(site, "row");
        let list = row.content().fragment();
        for style in BADGE_STYLES {
            ds.container(list.next(), style).content().text(style);
        }
    });
    assert_eq!(
        html.matches("<wa-badge").count(),
        BADGE_STYLES.len(),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
