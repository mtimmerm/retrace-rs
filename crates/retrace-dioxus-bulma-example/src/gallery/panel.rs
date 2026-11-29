//! Panels: Bulma's `panel`, a button group in the `panel` style, with a heading, whose
//! buttons, in the same style, are its blocks.
//!
//! A panel of files, each with an icon: clicking one makes it the active one.  Which
//! one that is is the text field's state, which the blocks set, so the demo needs none.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt, SiteRef, StandardDS,
};

use super::COLORS;
use crate::design_system::{
    AppDS, BUTTON_GROUP_STYLE_PANEL, ICON_STYLE_FILE_CODE, ICON_STYLE_FILE_LINES,
    ICON_STYLE_FOLDER, PANEL_BLOCK_PROP_ACTIVE, PANEL_PROP_COLOR,
};

/// The panel's blocks: each one's name, and its icon.
const FILES: [(&str, &str); 4] = [
    ("src", ICON_STYLE_FOLDER),
    ("main.rs", ICON_STYLE_FILE_CODE),
    ("Cargo.toml", ICON_STYLE_FILE_CODE),
    ("README.md", ICON_STYLE_FILE_LINES),
];

/// The panel demo.
pub struct PanelDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl PanelDemo {
    /// A panel demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for PanelDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A panel is a box with a heading, its label, above a list of blocks: a button \
             group, each of whose buttons is a block.  Click a block to make it the active \
             one.",
        );
        let showcase = ds.section(column.next(), "The panel");

        let props = ds.section(column.next(), "Properties");
        let active = ds.text_field(props.next(), "active", "Active block", "main.rs");
        let color = ds.choice_field(props.next(), "color", "Color", &COLORS, "primary");

        let panel = ds.button_group(showcase.next(), BUTTON_GROUP_STYLE_PANEL, "files");
        panel.label().text("Files");
        match color.first_chosen(&COLORS).unwrap_or("default") {
            "default" => panel.set_prop(PANEL_PROP_COLOR, PropValue::Null),
            color => panel.set_str(PANEL_PROP_COLOR, color),
        }
        // Every block's click is read first: a block that is clicked becomes the active
        // one, as the application sets the text field, which holds which one that is.
        // Then each block is marked with whether it is the active one.
        let blocks: Vec<_> = FILES
            .iter()
            .map(|(name, icon)| {
                let block = panel.add(name);
                ds.icon(block.icon(), icon);
                block.label().text(name);
                if block.is_clicked() {
                    active.set_value((*name).to_owned());
                }
                (*name, block)
            })
            .collect();
        for (name, block) in blocks {
            let mut is_active = false;
            active.with_value(&mut |active| is_active = active.as_str() == name);
            block.set_bool(PANEL_BLOCK_PROP_ACTIVE, is_active);
        }
    }
}
