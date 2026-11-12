//! The `display` interface: `rule`, `vrule`, and `spacer`.
//!
//! Display elements have no content of their own.  A rule divides, and a spacer takes
//! the space its siblings leave, pushing them apart.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::{DisplayControlExt, StandardDS};

use crate::common::GalleryDS;

pub struct DisplayDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl DisplayDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for DisplayDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A display element shows something fixed: a rule, or nothing but space.",
        );
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let spacer = ds.checkbox_field(props.next(), "spacer", "Spacer in the row", true);

        ds.text(showcase.next(), "Above a horizontal rule");
        ds.display(showcase.next(), "rule");
        ds.text(showcase.next(), "Below it");

        // A row with a vertical rule between two texts and, if wanted, a spacer that
        // pushes the last text to the right edge.
        let row = ds.container(showcase.next(), "row");
        row.init_number("gap", 1.0);
        row.init_str("width", ",");
        let cells = row.content().fragment();
        ds.text(cells.next(), "Left of the rule");
        ds.display(cells.next(), "vrule");
        ds.text(cells.next(), "Right of it");
        // Built only some of the time, so it goes at the end of the fragment: the
        // sites before it are the same either way ("Identity is the site").
        if spacer.value() == Some(true) {
            ds.display(cells.next(), "spacer");
            ds.text(cells.next(), "Pushed right by a spacer");
        }
    }
}
