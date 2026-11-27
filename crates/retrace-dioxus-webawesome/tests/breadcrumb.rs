//! Tests of the breadcrumb, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus_webawesome::{BUTTON_GROUP_STYLE_BREADCRUMB, BUTTON_STYLE_BREADCRUMB};

mod common;
use common::render;

#[test]
fn a_breadcrumb_is_a_wa_breadcrumb_of_its_items() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let trail = ds.button_group(site, BUTTON_GROUP_STYLE_BREADCRUMB, "path");
        trail.label().text("Folder");
        let home = trail.add("home");
        home.label().text("Home");
        home.icon().text("*");
        home.is_clicked();
        // An item whose clicks aren't listened for is disabled.
        let docs = trail.add("docs");
        docs.label().text("Documents");
        docs.badge().text("3");
    });
    // The label is the breadcrumb's; the icon and badge are the items' start and end.
    assert!(
        html.contains(
            "<wa-breadcrumb label=\"Folder\">\
             <wa-breadcrumb-item><span slot=\"start\">*</span>Home</wa-breadcrumb-item>\
             <wa-breadcrumb-item aria-disabled=\"true\">Documents<span slot=\"end\">3</span>\
             </wa-breadcrumb-item></wa-breadcrumb>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_breadcrumb_item_is_registered_for_buttons() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let item = ds.button(site, BUTTON_STYLE_BREADCRUMB, "item");
        item.label().text("Item");
        item.is_clicked();
    });
    assert!(
        html.contains("<wa-breadcrumb-item>Item</wa-breadcrumb-item>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
