//! Tests of the icons, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus::{PROP_CLASS, asset_url};
use retrace_dioxus_webawesome::{
    ICON_HOUSE, ICON_PAPER_PLANE, ICON_PROP_ANIMATION, ICON_PROP_AUTO_WIDTH, ICON_PROP_CANVAS,
    ICON_PROP_FLIP, ICON_PROP_LABEL, ICON_PROP_ROTATE, icons_base_url, register_icon,
};

mod common;
use common::{render, render_with};

#[test]
fn a_vendored_icon_is_a_wa_icon_of_its_svg_file() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let row = ds.container(site, "row");
        let list = row.content().fragment();
        ds.icon(list.next(), ICON_HOUSE);
        ds.icon(list.next(), ICON_PAPER_PLANE);
    });
    // The folder's URL: on Windows, without the Dioxus CLI, its path is made one.
    let base = asset_url(icons_base_url());
    assert!(
        html.contains(&format!(
            "<wa-icon src=\"{base}/house.svg\"></wa-icon><wa-icon src=\"{base}/paper-plane.svg\"></wa-icon>"
        )),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn an_app_registers_its_own_icons() {
    let ds = StandardElementDS::new();
    let (html, errors) = render_with(
        |host| register_icon(host, "rocket", "/assets/rocket.svg"),
        move |site| {
            ds.icon(site, "rocket");
        },
    );
    assert!(
        html.contains("<wa-icon src=\"/assets/rocket.svg\"></wa-icon>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn an_icon_that_isnt_registered_is_reported() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        ds.icon(site, "rocket");
    });
    assert!(!html.contains("wa-icon"), "{html}");
    assert_eq!(
        errors,
        [
            "Creating an element: no renderer is registered for elements with iface \"icon\" and style \"rocket\""
        ]
    );
}

#[test]
fn an_icons_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render_with(
        |host| register_icon(host, "star", "/star.svg"),
        move |site| {
            let icon = ds.icon(site, "star");
            icon.set_prop(PROP_CLASS, "gold".into());
            icon.set_prop(ICON_PROP_CANVAS, "square".into());
            icon.set_prop(ICON_PROP_AUTO_WIDTH, true.into());
            icon.set_prop(ICON_PROP_LABEL, "Favorite".into());
            icon.set_prop(ICON_PROP_ROTATE, 90.into());
            icon.set_prop(ICON_PROP_FLIP, "x".into());
            icon.set_prop(ICON_PROP_ANIMATION, "spin".into());
        },
    );
    assert!(
        html.contains(
            "<wa-icon class=\"gold\" src=\"/star.svg\" canvas=\"square\" auto-width=\"\" \
             label=\"Favorite\" rotate=\"90\" flip=\"x\" animation=\"spin\"></wa-icon>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
