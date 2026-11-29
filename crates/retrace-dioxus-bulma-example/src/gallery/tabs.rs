//! Tabs: Bulma's `tabs`, a selection group in the `tabs` style, whose options, in the
//! same style, are its tabs.
//!
//! A row of tabs, each with an icon, and below it, the content of the selected one, in
//! a `select` on the selection.  The tabs hold which one is selected, so the demo needs
//! no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use crate::design_system::{
    AppDS, ICON_STYLE_FILE_LINES, ICON_STYLE_IMAGE, ICON_STYLE_MICROPHONE, ICON_STYLE_VIDEO,
    SELECTION_GROUP_STYLE_TABS, TABS_PROP_ALIGNMENT, TABS_PROP_FULL_WIDTH, TABS_PROP_LOOK,
    TABS_PROP_SIZE,
};

/// The tabs: each one's value, its label, and its icon.
const TABS: [(&str, &str, &str); 4] = [
    ("pictures", "Pictures", ICON_STYLE_IMAGE),
    ("music", "Music", ICON_STYLE_MICROPHONE),
    ("videos", "Videos", ICON_STYLE_VIDEO),
    ("documents", "Documents", ICON_STYLE_FILE_LINES),
];
/// How the tabs can look.
const LOOKS: [&str; 4] = ["line", "boxed", "toggle", "toggle-rounded"];
/// Where the tabs can be.
const ALIGNMENTS: [&str; 3] = ["left", "centered", "right"];
/// Bulma's sizes of tabs.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The tabs demo.
pub struct TabsDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl TabsDemo {
    /// A tabs demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for TabsDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "Tabs are a selection group: a row of tabs, of which one is selected.  They have \
             no panels: the content of the selected tab goes in a select on the selection, \
             after the tabs.",
        );
        let showcase = ds.section(column.next(), "The tabs");
        let tabs_place = showcase.next();
        let content_place = showcase.next();

        let props = ds.section(column.next(), "Properties");
        let look = ds.choice_field(props.next(), "look", "Look", &LOOKS, "line");
        let alignment =
            ds.choice_field(props.next(), "alignment", "Alignment", &ALIGNMENTS, "left");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");
        let full = ds.checkbox_field(props.next(), "full", "Full width", false);

        // One tab at a time: selecting one turns the previous one off.
        let tabs = ds.selection(tabs_place, SELECTION_GROUP_STYLE_TABS, "media", false);
        tabs.label().text("Media");
        tabs.set_str(TABS_PROP_LOOK, look.first_chosen(&LOOKS).unwrap_or("line"));
        tabs.set_str(
            TABS_PROP_ALIGNMENT,
            alignment.first_chosen(&ALIGNMENTS).unwrap_or("left"),
        );
        tabs.set_str(
            TABS_PROP_SIZE,
            size.first_chosen(&SIZES).unwrap_or("normal"),
        );
        tabs.set_bool(TABS_PROP_FULL_WIDTH, full.value() == Some(true));
        for (value, label, icon) in TABS {
            let tab = tabs.add_option(value, value == "pictures");
            ds.icon(tab.icon(), icon);
            tab.label().text(label);
            // Asking whether the user changed it is what makes it live.
            tab.is_changed();
        }

        // The selected tab's content, after the tabs.  `select` shows the site for the
        // selected tab, and keeps the others, for when they are selected again.
        let selected = tabs
            .first_chosen(&TABS.map(|(value, _, _)| value))
            .unwrap_or("pictures");
        let label = TABS
            .iter()
            .find(|(value, _, _)| *value == selected)
            .map_or("", |(_, label, _)| label);
        ds.note(
            content_place.select(selected),
            &format!("The {} tab's content.", label.to_lowercase()),
        );
    }
}
