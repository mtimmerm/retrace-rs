//! The `display` interface: `rule`, `vrule`, and `spacer`.
//!
//! Display elements have no content of their own.  A rule divides, and a spacer takes
//! the space its siblings leave, pushing them apart.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

pub struct DisplayDemo;

impl Demo for DisplayDemo {
    fn iface(&self) -> &'static str {
        "display"
    }

    fn blurb(&self) -> &'static str {
        "A display element shows something fixed: a rule, or nothing but space."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let spacer = ds.checkbox_field(props.next(), "spacer", "Spacer in the row", true);

        ds.text(showcase.next(), "Above a horizontal rule");
        ds.display(showcase.next(), "rule");
        ds.text(showcase.next(), "Below it");

        // A row with a vertical rule between two texts and, if wanted, a spacer that
        // pushes the last text to the right edge.
        let row = ds.container(showcase.next(), "row");
        row.init_prop("gap", 1.into());
        row.init_prop("width", ",".into());
        let cells = row.content().fragment();
        ds.text(cells.next(), "Left of the rule");
        ds.display(cells.next(), "vrule");
        ds.text(cells.next(), "Right of it");
        if spacer.value() == Some(true) {
            ds.display(cells.next(), "spacer");
            ds.text(cells.next(), "Pushed right by a spacer");
        }
    }
}
