//! Tests of the tab group, rendered to HTML with `dioxus-ssr`.

use retrace_core::{DisplayControlExt, StandardDS, StandardElementDS};
use retrace_dioxus_webawesome::{SELECTION_GROUP_STYLE_TABS, TAB_GROUP_PROP_PLACEMENT};

mod common;
use common::render;

#[test]
fn a_tab_group_is_a_wa_tab_group_of_tabs_without_panels() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let tabs = ds.selection(site, SELECTION_GROUP_STYLE_TABS, "settings", false);
        tabs.set_str(TAB_GROUP_PROP_PLACEMENT, "start");
        for value in ["general", "privacy"] {
            let tab = tabs.add_option(value, value == "privacy");
            tab.label().text(value);
            tab.is_changed();
        }
    });
    // Each tab's panel name is its ID, and the selected one is active, and marked for
    // the script.
    assert!(
        html.contains(
            "<wa-tab-group placement=\"start\">\
             <wa-tab data-retrace-id=\"2\" slot=\"nav\" panel=\"settings-general\" \
             data-retrace-checked=false>general</wa-tab>\
             <wa-tab data-retrace-id=\"3\" slot=\"nav\" panel=\"settings-privacy\" active=\"\" \
             data-retrace-checked=true>privacy</wa-tab></wa-tab-group>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
