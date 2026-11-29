//! Progress bars: a native `<progress>` with Bulma's `progress` class, a number
//! formatter, in the `progress` style, and in a style for each of Bulma's colors.
//!
//! A bar of each color, at the value and size chosen, or without a value, which shows
//! that progress is being made, but not how much.  The demo needs no state: everything
//! it shows comes from its controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt, SiteRef, StandardDS,
};

use super::COLORS;
use crate::design_system::{AppDS, PROGRESS_PROP_SIZE, PROGRESS_PROP_VALUE, PROGRESS_STYLES};

/// Bulma's sizes of a progress bar.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The progress bar demo.
pub struct ProgressDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl ProgressDemo {
    /// A progress bar demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ProgressDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A progress bar shows a number, out of 100: it is a number formatter.  Its \
             style is its color, like progress-primary, or progress, in Bulma's own.",
        );
        let showcase = ds.section(column.next(), "Colors");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let value = ds.number_field(row.next(), "value", "Value", 0.0, 100.0, 40.0);
        let size = ds.choice_field(row.next(), "size", "Size", &SIZES, "normal");
        let indeterminate = ds.checkbox_field(props.next(), "unknown", "No value", false);
        let size = size.first_chosen(&SIZES).unwrap_or("normal");

        // A bar of each color: the styles are the plain one, then one for each color.
        for (color, style) in COLORS.iter().zip(PROGRESS_STYLES) {
            let column = ds.column(showcase.next(), 4.0);
            ds.note(column.next(), color);
            let bar = ds.number_formatter(column.next(), style, value.value());
            bar.set_str(PROGRESS_PROP_SIZE, size);
            if indeterminate.value() == Some(true) {
                // The formatter's value, set again, to nothing.
                bar.set_prop(PROGRESS_PROP_VALUE, PropValue::Null);
            }
        }
    }
}
