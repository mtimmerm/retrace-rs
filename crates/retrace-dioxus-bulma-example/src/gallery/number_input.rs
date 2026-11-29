//! Number inputs: a native `<input type="number">` with Bulma's `input` class, in the
//! `spinner` style, and a native `<input type="range">`, in the `slider` style.
//!
//! Each has a page of its own: one input of the style, whose slots and properties can
//! be changed, shows the number the user picks.  The input holds its own value, so the
//! demos need no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, Fragment, InputControl, SelectionControlExt, SiteRef,
    StandardDS,
};

use crate::design_system::{
    AppDS, NUMBER_PROP_PLACEHOLDER, NUMBER_PROP_ROUNDED, NUMBER_PROP_SIZE, NUMBER_PROP_STEP,
    NUMBER_STYLE_SLIDER, NUMBER_STYLE_SPINNER, SLIDER_PROP_STEP,
};

/// Bulma's sizes of a number input.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The number input demo: the `spinner` style.
pub struct NumberInputDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl NumberInputDemo {
    /// A number input demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for NumberInputDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let demo = NumberDemo::new(
            ds,
            site,
            "A number input holds a number between a minimum and a maximum, which the user \
             types in, or steps up and down.",
        );
        let row = ds.row(demo.props.next(), 16.0);
        let placeholder = ds.text_field(row.next(), "placeholder", "Placeholder", "0 to 100");
        let size = ds.choice_field(row.next(), "size", "Size", &SIZES, "normal");
        let row = ds.row(demo.props.next(), 24.0);
        let rounded = ds.checkbox_field(row.next(), "rounded", "Rounded", false);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // Changing whether the input is required replaces it, since that is fixed when
        // it is made; its minimum and maximum change on the input already there.
        let input = demo.input(NUMBER_STYLE_SPINNER, required.value() == Some(true));
        input.set_number(NUMBER_PROP_STEP, demo.step.value());
        placeholder.with_value(&mut |text| input.set_str(NUMBER_PROP_PLACEHOLDER, text));
        input.set_str(
            NUMBER_PROP_SIZE,
            size.first_chosen(&SIZES).unwrap_or("normal"),
        );
        input.set_bool(NUMBER_PROP_ROUNDED, rounded.value() == Some(true));
        input.set_enabled(enabled.value() == Some(true));
        demo.show_value(&*input);
    }
}

/// The slider demo: the `slider` style.
pub struct SliderDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl SliderDemo {
    /// A slider demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for SliderDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let demo = NumberDemo::new(
            ds,
            site,
            "A slider holds a number between a minimum and a maximum, which the user picks \
             by dragging its thumb along its track.",
        );
        let enabled = ds.checkbox_field(demo.props.next(), "enabled", "Enabled", true);

        let input = demo.input(NUMBER_STYLE_SLIDER, false);
        input.set_number(SLIDER_PROP_STEP, demo.step.value());
        input.set_enabled(enabled.value() == Some(true));
        demo.show_value(&*input);
    }
}

/// What the number demos have in common: a note about the style, the showcase, whose
/// place is reserved for the input, a field for each of the input's slots, and fields
/// for its range and step, in the properties section, where each demo adds the fields
/// for the style's own properties.
struct NumberDemo<'a> {
    /// The design system the demo is built with.
    ds: &'a AppDS,
    /// The showcase's column, for the input, and its value.
    showcase: Arc<dyn Fragment>,
    /// The properties section's column, for each demo's own properties.
    props: Arc<dyn Fragment>,
    /// The fields for the input's slots: its label, help, error, and description.
    slots: [Arc<dyn retrace_core::StringControl>; 4],
    /// The fields for the input's minimum and maximum.
    range: [Arc<dyn InputControl<f64>>; 2],
    /// The field for the amount the input steps by.
    step: Arc<dyn InputControl<f64>>,
}

impl<'a> NumberDemo<'a> {
    /// Build the parts of the demo that every style has, at `site`, with the `note`
    /// about the style.  The showcase is filled in once the controls below it have been
    /// read.
    fn new(ds: &'a AppDS, site: SiteRef, note: &str) -> Self {
        let column = ds.column(site, 16.0);
        ds.note(column.next(), note);
        let showcase = ds.section(column.next(), "The input");

        // Each of the input's slots has a field of its own.
        let slots = ds.section(column.next(), "Slots");
        let row = ds.row(slots.next(), 16.0);
        let label = ds.text_field(row.next(), "label", "Label", "Volume");
        let description = ds.text_field(
            row.next(),
            "description",
            "Description (a tooltip, for assistive technologies)",
            "How loud it plays",
        );
        let row = ds.row(slots.next(), 16.0);
        let help = ds.text_field(row.next(), "help", "Help", "From silent to loudest");
        let error = ds.text_field(row.next(), "error", "Error", "");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let min = ds.number_field(row.next(), "min", "Minimum", -1000.0, 1000.0, 0.0);
        let max = ds.number_field(row.next(), "max", "Maximum", -1000.0, 1000.0, 100.0);
        let step = ds.number_field(row.next(), "step", "Step", 0.0, 100.0, 1.0);
        Self {
            ds,
            showcase,
            props,
            slots: [label, help, error, description],
            range: [min, max],
            step,
        }
    }

    /// The input, in `style`, with the range, and the slots, of the fields.  The demo
    /// sets the style's own properties.
    fn input(&self, style: &'static str, required: bool) -> Arc<dyn InputControl<f64>> {
        let [min, max] = &self.range;
        let input = self.ds.number_input(
            self.showcase.next(),
            style,
            "volume",
            required,
            min.value(),
            max.value(),
            50.0,
        );
        // An empty slot is blanked, since a slot keeps its content until the build
        // changes it.
        let [label, help, error, description] = &self.slots;
        for (field, slot) in [
            (label, input.label()),
            (help, input.help()),
            (error, input.error()),
            (description, input.description()),
        ] {
            field.with_value(&mut |text| {
                if text.is_empty() {
                    slot.blank();
                } else {
                    slot.text(text);
                }
            });
        }
        input
    }

    /// Show the value of `input`, below it.  Asking whether the user changed it is what
    /// makes the presenter report what they pick; the value is the input's own state.
    fn show_value(&self, input: &dyn InputControl<f64>) {
        input.is_changed();
        self.ds
            .note(self.showcase.next(), &format!("Value: {}", input.value()));
    }
}
