//! The `list` interface: `plain`, `bullets`, and `numbered`.
//!
//! The three styles list the same items; the number of items can be changed.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 3] = ["plain", "bullets", "numbered"];
const ITEMS: [&str; 5] = ["Ingredients", "Mix", "Bake", "Cool", "Eat"];

pub struct ListDemo;

impl Demo for ListDemo {
    fn iface(&self) -> &'static str {
        "list"
    }

    fn blurb(&self) -> &'static str {
        "A list shows its items one under the other, with or without markers."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let count = ds.spinner_field(props.next(), "count", "Items", 0.0, 5.0, 3.0);

        let row = ds.row(showcase.next(), 4);
        for style in STYLES {
            // Each list in a column of its own with its name above it.  (A fragment
            // wouldn't do: its items would be laid out as separate items of the row.)
            let cell = ds.column(row.next(), 0);
            ds.note(cell.next(), style);
            // A list is a fragment: its items are added in order with `next`.
            let list = ds.list(cell.next(), style);
            for item in ITEMS.iter().take(count.value() as usize) {
                list.next().text(item);
            }
        }
    }
}
