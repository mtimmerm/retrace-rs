//! Tab groups: `<wa-tab-group>`, whose options are `<wa-tab>`s, in the `selection+` and
//! `selection` styles `tabs`.
//!
//! A row of tabs, and below it, the content of the selected one, in a `select` on the
//! selection.  The tabs hold what is selected, and the `select` keeps each tab's
//! content, so the demo needs no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};
use retrace_dioxus_webawesome::{SELECTION_GROUP_STYLE_TABS, TAB_GROUP_PROP_PLACEMENT};

use crate::common::GalleryDS;

/// The tabs: each one's value, and its label.
const TABS: [(&str, &str); 3] = [
    ("general", "General"),
    ("privacy", "Privacy"),
    ("advanced", "Advanced"),
];
const PLACEMENTS: [&str; 4] = ["top", "bottom", "start", "end"];

pub struct TabsDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl TabsDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for TabsDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A tab group is a selection group: a row of tabs, of which one is selected.  \
             It has no panels: the content of the selected tab goes in a select on the \
             selection, after the tabs.",
        );
        let showcase = ds.section(column.next(), "The tabs");
        let tabs_place = showcase.next();
        let content_place = showcase.next();

        let props = ds.section(column.next(), "Properties");
        let placement = ds.choice_field(props.next(), "placement", "Placement", &PLACEMENTS, "top");
        let enabled = ds.checkbox_field(props.next(), "enabled", "Advanced enabled", true);

        // One tab at a time: selecting one turns the previous one off.
        let tabs = ds.selection(tabs_place, SELECTION_GROUP_STYLE_TABS, "settings", false);
        tabs.set_str(
            TAB_GROUP_PROP_PLACEMENT,
            placement.first_chosen(&PLACEMENTS).unwrap_or("top"),
        );
        for (value, label) in TABS {
            let tab = tabs.add_option(value, value == "general");
            tab.label().text(label);
            tab.set_enabled(value != "advanced" || enabled.value() == Some(true));
            // Asking whether the user changed it is what makes it live ("Asking is
            // listening").
            tab.is_changed();
        }

        // The selected tab's content, after the tabs.  `select` shows the site for the
        // selected tab, and keeps the others, with their state, for when they are
        // selected again ("Hidden isn't unmounted"): type something, switch tabs, and
        // come back.
        let selected = tabs
            .first_chosen(&TABS.map(|(value, _)| value))
            .unwrap_or("general");
        let content = ds.column(content_place.select(selected), 16.0);
        match selected {
            "privacy" => {
                ds.checkbox_field(content.next(), "share", "Share usage statistics", false);
                ds.checkbox_field(content.next(), "history", "Keep history", true);
            }
            "advanced" => {
                ds.number_field(
                    content.next(),
                    "cache",
                    "Cache size (MB)",
                    0.0,
                    1024.0,
                    64.0,
                );
            }
            _ => {
                ds.text_field(content.next(), "name", "Display name", "Ada");
            }
        }
    }
}
