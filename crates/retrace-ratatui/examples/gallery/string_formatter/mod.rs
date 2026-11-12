//! The `stringFormatter` interface: `text`, `heading`, `dim`, and `code`.
//!
//! The four styles show the same text, which can be edited.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

const STYLES: [&str; 4] = ["text", "heading", "dim", "code"];

pub struct StringFormatterDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl StringFormatterDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for StringFormatterDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A string formatter shows a string in a style; long text wraps.",
        );
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let text = ds.text_field(
            props.next(),
            "text",
            "Text",
            "The quick brown fox jumps over the lazy dog.",
        );

        for style in STYLES {
            let row = ds.row(showcase.next(), 2);
            ds.string_formatter(row.next(), "dim", &format!("{style:>8}"));
            text.with_value(&mut |text| {
                ds.string_formatter(row.next(), style, text);
            });
        }
    }
}
