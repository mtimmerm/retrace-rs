//! The `numberInput` interface: `field`, `spinner`, and `slider`.
//!
//! The three styles edit the same value, so changing one changes them all; buttons
//! change it from the application's side, and the range and step can be set.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 3] = ["field", "spinner", "slider"];

struct State {
    /// The one value all three inputs edit; NaN means no value.
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: f64,
    enabled: bool,
}

pub struct NumberInputDemo {
    state: Mutex<State>,
}

impl Default for NumberInputDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                value: 50.0,
                min: 0.0,
                max: 100.0,
                step: 5.0,
                precision: 0.0,
                enabled: true,
            }),
        }
    }
}

impl Demo for NumberInputDemo {
    fn iface(&self) -> &'static str {
        "numberInput"
    }

    fn blurb(&self) -> &'static str {
        "A number input edits a number, kept within a range if one is given."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ds.section(column.next(), "Styles, all editing one value");
        for style in STYLES {
            let input = ds.number_input(
                showcase.next(),
                style,
                style,
                false,
                st.min,
                st.max,
                st.value,
            );
            input.label().text(&format!("The {style}"));
            input.set_prop("label_pos", "left".into());
            input.set_prop("step", st.step.into());
            input.set_prop("precision", st.precision.into());
            input.set_enabled(st.enabled);
            if input.is_changed() {
                st.value = input.value();
                // The other inputs were built with the old value (or will be built
                // with the new one), so ask for another build to bring them in line.
                GalleryDS::refresh(site);
            } else {
                input.set_value(st.value);
            }
        }
        ds.note(showcase.next(), &format!("Value: {}", st.value));
        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "down", "-10") {
            st.value -= 10.0;
        }
        if ds.sec_button(row.next(), "up", "+10") {
            st.value += 10.0;
        }
        if ds.sec_button(row.next(), "none", "No value") {
            st.value = f64::NAN;
        }

        let props = ds.section(column.next(), "Properties");
        let mut changed = false;
        let row = ds.row(props.next(), 2);
        changed |= ds.number_prop(row.next(), "min", "Minimum", &mut st.min, -1000.0, 1000.0);
        changed |= ds.number_prop(row.next(), "max", "Maximum", &mut st.max, -1000.0, 1000.0);
        let row = ds.row(props.next(), 2);
        changed |= ds.number_prop(row.next(), "step", "Step", &mut st.step, 0.1, 100.0);
        changed |= ds.number_prop(
            row.next(),
            "precision",
            "Decimals",
            &mut st.precision,
            0.0,
            4.0,
        );
        changed |= ds.bool_prop(props.next(), "enabled", "Enabled", &mut st.enabled);
        if changed {
            GalleryDS::refresh(site);
        }
    }
}
