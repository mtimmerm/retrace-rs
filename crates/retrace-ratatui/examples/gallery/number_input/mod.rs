//! The `numberInput` interface: `field`, `spinner`, and `slider`.
//!
//! The three styles edit the same value, so changing one changes them all; buttons
//! change it from the application's side, and the range and step can be set.

use parking_lot::Mutex;
use retrace::core::ChildPosition;
use retrace::mutex_refresh::refresh_lock;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 3] = ["field", "spinner", "slider"];

/// The demo's own state: the one value that all three inputs edit (NaN for none).
/// Each input holds a value of its own, so the demo keeps the one they share and
/// copies it into them.
pub struct NumberInputDemo {
    value: Mutex<f64>,
}

impl Default for NumberInputDemo {
    fn default() -> Self {
        Self {
            value: Mutex::new(50.0),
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
        let column = site.fragment();
        let showcase = ds.section(column.next(), "Styles, all editing one value");
        // Reserve a place for the inputs, which are built after the controls below.
        let inputs = ds.column(showcase.next(), 1);

        // Changing the shared value through this lock asks for another build, which
        // brings every input built from the old value up to date.
        let mut value = refresh_lock(&self.value, site.context());

        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "down", "-10") {
            *value.as_changed() -= 10.0;
        }
        if ds.sec_button(row.next(), "up", "+10") {
            *value.as_changed() += 10.0;
        }
        if ds.sec_button(row.next(), "none", "No value") {
            *value.as_changed() = f64::NAN;
        }

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 2);
        let min = ds.spinner_field(row.next(), "min", "Minimum", -1000.0, 1000.0, 0.0);
        let max = ds.spinner_field(row.next(), "max", "Maximum", -1000.0, 1000.0, 100.0);
        let row = ds.row(props.next(), 2);
        let step = ds.spinner_field(row.next(), "step", "Step", 0.1, 100.0, 5.0);
        let precision = ds.spinner_field(row.next(), "precision", "Decimals", 0.0, 4.0, 0.0);
        let enabled = ds.checkbox_field(props.next(), "enabled", "Enabled", true);

        // The inputs.  The range is passed on every build, and updates the input; the
        // value passed is only its value when it is created.
        for style in STYLES {
            let input = ds.number_input(
                inputs.next(),
                style,
                style,
                false,
                min.value(),
                max.value(),
                *value,
            );
            input.label().text(&format!("The {style}"));
            input.init_prop("label_pos", "left".into());
            input.set_prop("step", step.value().into());
            input.set_prop("precision", precision.value().into());
            input.set_enabled(enabled.value() == Some(true));
            if input.is_changed() {
                // The user changed this one: it is the new shared value.
                *value.as_changed() = input.value();
            } else {
                input.set_value(*value);
            }
        }
        ds.note(showcase.next(), &format!("Value: {}", *value));
    }
}
