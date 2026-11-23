//! Tests of the button, rendered to HTML with `dioxus-ssr`.

use retrace::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::BUTTON_STYLES;

mod common;
use common::render;

#[test]
fn a_button_is_a_wa_button_of_its_variant_and_size() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let button = ds.button(site, "brand-l", "ok");
        button.label().text("OK");
        button.set_prop("appearance", "outlined".into());
        button.set_prop("pill", true.into());
        button.is_clicked();
    });
    assert!(
        html.contains(
            "<wa-button data-retrace-id=\"1\" variant=\"brand\" size=\"l\" appearance=\"outlined\" pill=\"\">OK</wa-button>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_buttons_class_property_is_its_class() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let button = ds.button(site, "brand-m", "ok");
        button.label().text("OK");
        button.set_prop(PROP_CLASS, "wide".into());
        button.is_clicked();
    });
    assert!(
        html.contains("<wa-button class=\"wide\" data-retrace-id=\"1\" variant=\"brand\" size=\"m\">OK</wa-button>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_icon_and_badge_are_before_and_after_the_label_only_when_there_are_any() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = site.fragment();
        let plain = ds.button(list.next(), "neutral-m", "plain");
        plain.label().text("Plain");
        plain.is_clicked();
        let decorated = ds.button(list.next(), "neutral-m", "decorated");
        decorated.label().text("Decorated");
        decorated.icon().text("*");
        decorated.badge().text("3");
        decorated.is_clicked();
    });
    assert!(
        html.contains("size=\"m\">Plain</wa-button>"),
        "the empty slots are left out: {html}"
    );
    assert!(
        html.contains(
            "size=\"m\"><span slot=\"start\">*</span>Decorated<span slot=\"end\">3</span></wa-button>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_button_is_disabled_unless_it_is_enabled_and_its_clicks_are_listened_for() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = site.fragment();
        let live = ds.button(list.next(), "success-s", "live");
        live.label().text("Live");
        live.is_clicked();
        let unread = ds.button(list.next(), "success-s", "unread");
        unread.label().text("Unread");
        let disabled = ds.button(list.next(), "success-s", "disabled");
        disabled.label().text("Disabled");
        disabled.set_enabled(false);
        disabled.is_clicked();
    });
    assert!(html.contains("size=\"s\">Live</wa-button>"), "{html}");
    assert!(
        html.contains("size=\"s\" disabled=true>Unread</wa-button>"),
        "{html}"
    );
    assert!(
        html.contains("size=\"s\" disabled=true>Disabled</wa-button>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn every_style_is_registered() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = site.fragment();
        for style in BUTTON_STYLES {
            let button = ds.button(list.next(), style, style);
            button.label().text(style);
            button.is_clicked();
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(html.matches("<wa-button").count(), BUTTON_STYLES.len());
    assert!(html.contains("variant=\"danger\" size=\"xl\""), "{html}");
}
