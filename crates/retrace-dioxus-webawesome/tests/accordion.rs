//! Tests of the accordion, rendered to HTML with `dioxus-ssr`.

use retrace::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    ACCORDION_PROP_APPEARANCE, ACCORDION_PROP_HEADING_LEVEL, ACCORDION_PROP_ICON_PLACEMENT,
    EXPANDER_GROUP_STYLE_ACCORDION,
};

mod common;
use common::render;

#[test]
fn an_accordion_is_a_wa_accordion_of_its_items() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let group = ds.expander_group(site, EXPANDER_GROUP_STYLE_ACCORDION, "faq", false);
        group.set_prop(PROP_CLASS, "help".into());
        group.set_prop(ACCORDION_PROP_APPEARANCE, "plain".into());
        group.set_prop(ACCORDION_PROP_ICON_PLACEMENT, "start".into());
        group.set_prop(ACCORDION_PROP_HEADING_LEVEL, 2.into());
        let first = group.add("first");
        first.label().text("First");
        first.content().text("One");
        first.set_expanded(true);
        first.is_changed();
        let second = group.add("second");
        second.label().text("Second");
        second.set_enabled(false);
    });
    // Each item has a hidden check box, which reports the user's expanding and
    // collapsing it.
    assert!(
        html.contains(
            "<wa-accordion class=\"help\" appearance=\"plain\" icon-placement=\"start\" \
             heading-level=\"2\">\
             <wa-accordion-item expanded=\"\">\
             <input type=\"checkbox\" hidden=\"true\" data-retrace-expanded=\"\"/>\
             <span slot=\"label\">First</span>One</wa-accordion-item>\
             <wa-accordion-item disabled=true>\
             <input type=\"checkbox\" hidden=\"true\" data-retrace-expanded=\"\"/>\
             <span slot=\"label\">Second</span></wa-accordion-item>\
             </wa-accordion>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
