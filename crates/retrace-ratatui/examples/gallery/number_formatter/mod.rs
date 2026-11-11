//! The `numberFormatter` interface: `integer`, `decimal`, `percent`, and `gauge`.
//!
//! The four styles show the same number, chosen with a slider.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 4] = ["integer", "decimal", "percent", "gauge"];

pub struct NumberFormatterDemo;

impl Demo for NumberFormatterDemo {
    fn iface(&self) -> &'static str {
        "numberFormatter"
    }

    fn blurb(&self) -> &'static str {
        "A number formatter shows a number whole, as a decimal, as a percentage, or on a gauge."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let value = ds.number_input(props.next(), "slider", "value", false, 0.0, 2000.0, 1234.5);
        value.label().text("Value");
        value.init_prop("label_pos", "left".into());
        value.init_prop("step", 0.5.into());
        value.init_prop("precision", 1.into());
        let precision = ds.spinner_field(props.next(), "precision", "Decimals", 0.0, 4.0, 2.0);

        for style in STYLES {
            let row = ds.row(showcase.next(), 2);
            ds.string_formatter(row.next(), "dim", &format!("{style:>8}"));
            // A gauge shows where the value is between its `minValue` and `maxValue`
            // properties (0 and 1 unless set); the others show the value itself.
            let formatter = ds.number_formatter(row.next(), style, value.value());
            formatter.set_prop("precision", precision.value().into());
            if style == "gauge" {
                formatter.init_prop("maxValue", 2000.into());
                formatter.init_prop("width", 30.into());
            }
        }
        ds.note(
            showcase.next(),
            "A percentage is of one, so 1 shows as 100%; this gauge runs from 0 to 2000.",
        );
    }
}
