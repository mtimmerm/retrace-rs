//! The `list` interface: `plain`, `bullets`, and `numbered`.
//!
//! The three styles list the same items; the number of items can be changed.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

const STYLES: [&str; 3] = ["plain", "bullets", "numbered"];
const ITEMS: [&str; 5] = ["Ingredients", "Mix", "Bake", "Cool", "Eat"];

pub struct ListDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl ListDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ListDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A list shows its items one under the other, with or without markers.",
        );
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let count = ds.spinner_field(props.next(), "count", "Items", 0.0, 5.0, 3.0);

        let row = ds.row(showcase.next(), 4);
        for style in STYLES {
            // Each list in a column of its own with its name above it.  (A fragment
            // wouldn't do: its items would be laid out as separate items of the row.)
            let cell = ds.column(row.next(), 0);
            ds.note(cell.next(), style);
            // A list is a fragment: its items are added in order with `next`, and
            // identified by their order.  Items only come and go at the end here, so
            // that's enough; a list whose items move about should use `mapped()`.
            let list = ds.list(cell.next(), style);
            for item in ITEMS.iter().take(count.value() as usize) {
                list.next().text(item);
            }
        }
    }
}
