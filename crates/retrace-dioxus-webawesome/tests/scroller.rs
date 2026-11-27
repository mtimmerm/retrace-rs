//! Tests of the scroller, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    CONTAINER_STYLE_SCROLLER, SCROLLER_PROP_ORIENTATION, SCROLLER_PROP_WITHOUT_SCROLLBAR,
    SCROLLER_PROP_WITHOUT_SHADOW,
};

mod common;
use common::render;

#[test]
fn a_scroller_is_a_wa_scroller_of_its_content() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let scroller = ds.container(site, CONTAINER_STYLE_SCROLLER);
        scroller.content().text("A long line");
    });
    assert!(
        html.contains("<wa-scroller>A long line</wa-scroller>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_scrollers_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let scroller = ds.container(site, CONTAINER_STYLE_SCROLLER);
        scroller.set_prop(PROP_CLASS, "log".into());
        scroller.set_prop(SCROLLER_PROP_ORIENTATION, "vertical".into());
        scroller.set_prop(SCROLLER_PROP_WITHOUT_SCROLLBAR, true.into());
        scroller.set_prop(SCROLLER_PROP_WITHOUT_SHADOW, false.into());
        scroller.content().text("Lines");
    });
    // A Boolean that is false leaves its attribute out.
    assert!(
        html.contains(
            "<wa-scroller class=\"log\" orientation=\"vertical\" without-scrollbar=\"\">Lines\
             </wa-scroller>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
