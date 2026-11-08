//! The `display` interface: `rule`, `vrule`, and `spacer`.
//!
//! Display elements have no content of their own.  A rule divides, and a spacer takes
//! the space its siblings leave, pushing them apart.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

struct State {
    spacer: bool,
}

pub struct DisplayDemo {
    state: Mutex<State>,
}

impl Default for DisplayDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State { spacer: true }),
        }
    }
}

impl Demo for DisplayDemo {
    fn iface(&self) -> &'static str {
        "display"
    }

    fn blurb(&self) -> &'static str {
        "A display element shows something fixed: a rule, or nothing but space."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ui.section(column.next(), "Styles");
        ui.text(showcase.next(), "Above a horizontal rule");
        ds.display(showcase.next(), "rule");
        ui.text(showcase.next(), "Below it");

        // A row with a vertical rule between two texts and, if wanted, a spacer that
        // pushes the last text to the right edge.
        let row = ds.container(showcase.next(), "row");
        row.set_prop("gap", 1.into());
        row.set_prop("width", ",".into());
        let cells = row.content().fragment();
        ui.text(cells.next(), "Left of the rule");
        ds.display(cells.next(), "vrule");
        ui.text(cells.next(), "Right of it");
        if st.spacer {
            ds.display(cells.next(), "spacer");
            ui.text(cells.next(), "Pushed right by a spacer");
        }

        let props = ui.section(column.next(), "Properties");
        if ui.bool_prop(props.next(), "spacer", "Spacer in the row", &mut st.spacer) {
            Ui::refresh(site);
        }
    }
}
