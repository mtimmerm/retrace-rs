//! The `icon` interface: every registered icon name.
//!
//! An icon's style is its name; the default widgets register a fixed set of names,
//! listed in [`retrace_ratatui::default_widgets::icon::ICONS`].

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::{DisplayControlExt, StandardDS};
use retrace_ratatui::default_widgets::icon::ICONS;

use crate::common::GalleryDS;

pub struct IconDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl IconDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for IconDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(column.next(), "An icon is a single glyph, chosen by name.");
        let showcase = ds.section(column.next(), "Names");
        // Four icons per row, each beside its name.
        for names in ICONS.chunks(4) {
            let row = ds.row(showcase.next(), 1);
            for (name, _) in names {
                let cell = ds.container(row.next(), "row");
                cell.set_number("gap", 1.0);
                cell.set_number("width", 14.0);
                let parts = cell.content().fragment();
                ds.icon(parts.next(), name);
                ds.note(parts.next(), name);
            }
        }
        ds.note(
            column.next(),
            "Icons go in the icon slots of buttons, inputs, and selection groups too.",
        );
    }
}
