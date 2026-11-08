//! The `numberFormatter` interface: `integer`, `decimal`, `percent`, and `gauge`.
//!
//! The four styles show the same number, chosen with a slider.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

const STYLES: [&str; 4] = ["integer", "decimal", "percent", "gauge"];

struct State {
    value: f64,
    precision: f64,
}

pub struct NumberFormatterDemo {
    state: Mutex<State>,
}

impl Default for NumberFormatterDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                value: 1234.5,
                precision: 2.0,
            }),
        }
    }
}

impl Demo for NumberFormatterDemo {
    fn iface(&self) -> &'static str {
        "numberFormatter"
    }

    fn blurb(&self) -> &'static str {
        "A number formatter shows a number whole, as a decimal, as a percentage, or on a gauge."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ui.section(column.next(), "Styles");
        for style in STYLES {
            let row = ui.row(showcase.next(), 2);
            ds.string_formatter(row.next(), "dim", &format!("{style:>8}"));
            // A gauge shows where the value is between its `minValue` and `maxValue`
            // properties (0 and 1 unless set); the others show the value itself.
            let formatter = ds.number_formatter(row.next(), style, st.value);
            formatter.set_prop("precision", st.precision.into());
            if style == "gauge" {
                formatter.set_prop("maxValue", 2000.into());
                formatter.set_prop("width", 30.into());
            }
        }

        ui.note(
            showcase.next(),
            "A percentage is of one, so 1 shows as 100%; this gauge runs from 0 to 2000.",
        );

        let props = ui.section(column.next(), "Properties");
        let mut changed = false;
        let value = ds.number_input(
            props.next(),
            "slider",
            "value",
            false,
            0.0,
            2000.0,
            st.value,
        );
        value.label().text("Value");
        value.set_prop("label_pos", "left".into());
        value.set_prop("step", 0.5.into());
        value.set_prop("precision", 1.into());
        if value.is_changed() {
            st.value = value.value();
            changed = true;
        } else {
            value.set_value(st.value);
        }
        changed |= ui.number_prop(
            props.next(),
            "precision",
            "Decimals",
            &mut st.precision,
            0.0,
            4.0,
        );
        if changed {
            Ui::refresh(site);
        }
    }
}
