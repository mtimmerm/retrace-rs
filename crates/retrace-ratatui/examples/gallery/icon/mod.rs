//! The `icon` interface: every registered icon name.
//!
//! An icon's style is its name; the default widgets register a fixed set of names,
//! listed in [`retrace_ratatui::default_widgets::icon::ICONS`].

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;
use retrace_ratatui::default_widgets::icon::ICONS;

use crate::common::{Demo, Ui};

pub struct IconDemo;

impl Demo for IconDemo {
    fn iface(&self) -> &'static str {
        "icon"
    }

    fn blurb(&self) -> &'static str {
        "An icon is a single glyph, chosen by name."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let column = site.fragment();
        let showcase = ui.section(column.next(), "Names");
        // Four icons per row, each beside its name.
        for names in ICONS.chunks(4) {
            let row = ui.row(showcase.next(), 1);
            for (name, _) in names {
                let cell = ds.container(row.next(), "row");
                cell.set_prop("gap", 1.into());
                cell.set_prop("width", 14.into());
                let parts = cell.content().fragment();
                ds.icon(parts.next(), name);
                ui.note(parts.next(), name);
            }
        }
        ui.note(
            column.next(),
            "Icons go in the icon slots of buttons, inputs, and selection groups too.",
        );
    }
}
