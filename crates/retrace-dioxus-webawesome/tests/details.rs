//! Tests of the details, dialog, and drawer, rendered to HTML with `dioxus-ssr`.

use retrace_core::{DisplayControlExt, StandardDS, StandardElementDS};
use retrace_dioxus_webawesome::{
    DETAILS_PROP_APPEARANCE, DRAWER_PROP_PLACEMENT, EXPANDER_STYLE_DETAILS, EXPANDER_STYLE_DIALOG,
    EXPANDER_STYLE_DRAWER,
};

mod common;
use common::render;

#[test]
fn a_details_is_a_wa_details_marked_with_whether_it_is_expanded() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let details = ds.expander(site, EXPANDER_STYLE_DETAILS, "faq");
        details.label().text("Summary");
        details.description().text("Not shown");
        details.content().text("Content");
        details.set_str(DETAILS_PROP_APPEARANCE, "filled");
        details.set_expanded(true);
        details.is_changed();
    });
    // The marker is what the element says, which the script compares the details'
    // changes with.
    assert!(
        html.contains(
            "<wa-details data-retrace-id=\"1\" open=true data-retrace-expanded=true \
             appearance=\"filled\"><span slot=\"summary\">Summary</span>Content</wa-details>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_dialog_and_a_drawer_are_rendered_only_while_expanded() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = ds.container(site, "col").content().fragment();
        let closed = ds.expander(list.next(), EXPANDER_STYLE_DIALOG, "closed");
        closed.content().text("Hidden");
        let dialog = ds.expander(list.next(), EXPANDER_STYLE_DIALOG, "dialog");
        dialog.label().text("Not shown");
        dialog.content().text("Shown");
        dialog.set_expanded(true);
        let drawer = ds.expander(list.next(), EXPANDER_STYLE_DRAWER, "drawer");
        drawer.set_str(DRAWER_PROP_PLACEMENT, "start");
        drawer.content().text("Sliding");
        drawer.set_expanded(true);
    });
    assert!(!html.contains("Hidden"), "{html}");
    assert!(!html.contains("Not shown"), "{html}");
    assert!(
        html.contains("<wa-dialog open=true without-header=\"\">Shown</wa-dialog>"),
        "{html}"
    );
    assert!(
        html.contains(
            "<wa-drawer open=true without-header=\"\" placement=\"start\">Sliding</wa-drawer>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
