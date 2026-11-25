//! Number inputs: `<wa-number-input>`, in the `spinner` style, and `<wa-slider>`, in the
//! `slider` style.
//!
//! A number input and a slider show the same number: each follows the other, through
//! the application.  The demo has no state of its own: the number is the inputs'.

use std::sync::Arc;

use retrace::{ChildPosition, DisplayControlExt, EncapsulatedComponent, StandardDS};
use retrace_dioxus_webawesome::{
    NUMBER_INPUT_STYLE_SLIDER, NUMBER_INPUT_STYLE_SPINNER, SLIDER_PROP_STEP,
    SLIDER_PROP_WITH_MARKERS, SLIDER_PROP_WITH_TOOLTIP,
};

use crate::common::GalleryDS;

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
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A number input holds a number between a minimum and a maximum: typed in and \
             stepped, or dragged along a slider.",
        );
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let step = ds.number_field(row.next(), "step", "Slider step", 1.0, 25.0, 5.0);
        let markers = ds.checkbox_field(row.next(), "markers", "Markers", false);
        let tooltip = ds.checkbox_field(row.next(), "tooltip", "Tooltip", true);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // The minimum and maximum are fixed when an input is made, like its style.
        let spinner = ds.number_input(
            showcase.next(),
            NUMBER_INPUT_STYLE_SPINNER,
            "spinner",
            false,
            0.0,
            100.0,
            50.0,
        );
        spinner.label().text("Volume");
        let slider = ds.number_input(
            showcase.next(),
            NUMBER_INPUT_STYLE_SLIDER,
            "slider",
            false,
            0.0,
            100.0,
            50.0,
        );
        slider.label().text("Volume");
        slider.set_number(SLIDER_PROP_STEP, step.value());
        slider.set_bool(SLIDER_PROP_WITH_MARKERS, markers.value() == Some(true));
        slider.set_bool(SLIDER_PROP_WITH_TOOLTIP, tooltip.value() == Some(true));
        let enabled = enabled.value() == Some(true);
        spinner.set_enabled(enabled);
        slider.set_enabled(enabled);

        // Each follows the other: when the user changes one, the application sets the
        // other's value.  Both are built again in this build anyway, so this is all it
        // takes to keep them together.
        if spinner.is_changed() {
            slider.set_value(spinner.value());
        }
        if slider.is_changed() {
            spinner.set_value(slider.value());
        }
        ds.note(showcase.next(), &format!("Value: {}", slider.value()));
    }
}
