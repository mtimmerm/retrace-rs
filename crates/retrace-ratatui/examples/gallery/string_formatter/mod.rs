//! The `stringFormatter` interface: `text`, `heading`, `dim`, and `code`.
//!
//! The four styles show the same text, which can be edited.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 4] = ["text", "heading", "dim", "code"];

pub struct StringFormatterDemo;

impl Demo for StringFormatterDemo {
    fn iface(&self) -> &'static str {
        "stringFormatter"
    }

    fn blurb(&self) -> &'static str {
        "A string formatter shows a string in a style; long text wraps."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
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
            ds.string_formatter(row.next(), style, &text.value());
        }
    }
}
