//! Tests of the callout, rendered to HTML with `dioxus-ssr`.

use retrace_core::{DisplayControlExt, StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    CALLOUT_PROP_APPEARANCE, CALLOUT_SLOT_ICON, CALLOUT_STYLES, CONTAINER_STYLE_CALLOUT_WARNING_M,
};

mod common;
use common::render;

#[test]
fn a_callout_is_a_wa_callout_of_its_variant_and_size() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let callout = ds.container(site, CONTAINER_STYLE_CALLOUT_WARNING_M);
        callout.set_str(PROP_CLASS, "note");
        callout.set_str(CALLOUT_PROP_APPEARANCE, "outlined");
        callout.slot(CALLOUT_SLOT_ICON).text("!");
        callout.content().text("Careful");
    });
    assert!(
        html.contains(
            "<wa-callout class=\"note\" variant=\"warning\" size=\"m\" appearance=\"outlined\">\
             <span slot=\"icon\">!</span>Careful</wa-callout>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_callout_without_an_icon_leaves_its_icon_slot_out() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = ds.container(site, "col").content().fragment();
        for style in CALLOUT_STYLES {
            ds.container(list.next(), style).content().text(style);
        }
    });
    assert_eq!(html.matches("<wa-callout").count(), CALLOUT_STYLES.len());
    assert!(
        html.contains("<wa-callout variant=\"danger\" size=\"xl\">callout-danger-xl</wa-callout>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
