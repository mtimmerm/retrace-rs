//! The `numberInput` interface: `field`, `spinner`, and `slider`.
//!
//! The three styles edit the same value, so changing one changes them all; buttons
//! change it from the application's side, and the range and step can be set.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace::components::{
    BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate, EncapsulatedComponent,
};
use retrace::core::ChildPosition;
use retrace::mutex_refresh::refresh_lock;
use retrace::standard_controls::{DisplayControlExt, StandardDS};

use crate::common::GalleryDS;

const STYLES: [&str; 3] = ["field", "spinner", "slider"];

/// The number input demo: a factory that puts a [`NumberInputDemoInstance`] at a site.
/// The factory is shared, so the demo's own state belongs to the instance, which
/// lives at the site.
pub struct NumberInputDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl NumberInputDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for NumberInputDemo {
    /// Reuse the instance already at the site, or make a new one.
    ///
    /// This factory is shared, so it can't hold the demo's state: the instance it puts
    /// at the site does, and lives as long as the site keeps it (see "Components are
    /// objects" in `common.rs`).  `reuse_or_set` is how a site keeps what is already
    /// there ("Sites, not a virtual DOM").
    fn at(&self, site: &dyn ChildPosition) {
        site.reuse_or_set(
            |old: &NumberInputDemoInstance| {
                // The same kind of node is already here: keep it, with its state, and
                // mark it to be built again.
                old.base.reset();
                true
            },
            |ctx| NumberInputDemoInstance {
                base: ComponentBase::new(ctx.clone()),
                ds: self.ds.clone(),
                value: Mutex::new(50.0),
            },
        );
    }
}

/// An instance of the number input demo, at its site: a component node, with the state
/// that no control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct NumberInputDemoInstance {
    base: ComponentBase,
    ds: Arc<GalleryDS>,
    /// The demo's own state: the one value that all three inputs edit (NaN for none).
    /// Each input holds a value of its own, so the demo keeps the one they share and
    /// copies it into them.
    value: Mutex<f64>,
}

impl ComponentImpl for NumberInputDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    /// Build the demo into the instance's own site.
    fn build(&self, site: &dyn ChildPosition) -> BuildResult {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A number input edits a number, kept within a range if one is given.",
        );
        let showcase = ds.section(column.next(), "Styles, all editing one value");
        // Reserve a place for the inputs, which are built after the controls below.
        let inputs = ds.column(showcase.next(), 1);

        // Changing the shared value through this lock asks for another build, which
        // brings every input built from the old value up to date.
        let mut value = refresh_lock(&self.value, site.context());

        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "down", "-10").is_clicked() {
            *value.as_changed() -= 10.0;
        }
        if ds.sec_button(row.next(), "up", "+10").is_clicked() {
            *value.as_changed() += 10.0;
        }
        if ds.sec_button(row.next(), "none", "No value").is_clicked() {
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
        // value passed is only its value when it is created ("Defaults only apply
        // once"), so the shared value is copied in with `set_value`.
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
            input.init_str("label_pos", "left");
            input.set_number("step", step.value());
            input.set_number("precision", precision.value());
            input.set_enabled(enabled.value() == Some(true));
            if input.is_changed() {
                // The user changed this one: it is the new shared value.
                *value.as_changed() = input.value();
            } else {
                input.set_value(*value);
            }
        }
        ds.note(showcase.next(), &format!("Value: {}", *value));
        Ok(())
    }
}
