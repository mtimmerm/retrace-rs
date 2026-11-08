//! The `list` interface: `plain`, `bullets`, and `numbered`.
//!
//! The three styles list the same items; the number of items can be changed.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

const STYLES: [&str; 3] = ["plain", "bullets", "numbered"];
const ITEMS: [&str; 5] = ["Ingredients", "Mix", "Bake", "Cool", "Eat"];

struct State {
    count: f64,
}

pub struct ListDemo {
    state: Mutex<State>,
}

impl Default for ListDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State { count: 3.0 }),
        }
    }
}

impl Demo for ListDemo {
    fn iface(&self) -> &'static str {
        "list"
    }

    fn blurb(&self) -> &'static str {
        "A list shows its items one under the other, with or without markers."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ui.section(column.next(), "Styles");
        let row = ui.row(showcase.next(), 4);
        for style in STYLES {
            // Each list in a column of its own with its name above it.  (A fragment
            // wouldn't do: its items would be laid out as separate items of the row.)
            let cell = ds.container(row.next(), "col").content().fragment();
            ui.note(cell.next(), style);
            // A list is a fragment: its items are added in order with `next`.
            let list = ds.list(cell.next(), style);
            for item in ITEMS.iter().take(st.count as usize) {
                list.next().text(item);
            }
        }

        let props = ui.section(column.next(), "Properties");
        if ui.number_prop(props.next(), "count", "Items", &mut st.count, 0.0, 5.0) {
            Ui::refresh(site);
        }
    }
}
