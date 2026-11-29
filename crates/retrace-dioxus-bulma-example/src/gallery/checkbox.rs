//! Checkboxes: a native `<input type="checkbox">` in a `<label>` with Bulma's
//! `checkbox` class, a Boolean input in the `checkbox` style.
//!
//! One check box, whose slots and properties can be changed, shows whether the user
//! checked it.  The check box holds its own value, so the demo needs no state.

use std::sync::Arc;

use retrace_core::{EncapsulatedComponent, SiteRef, StandardDS};

use super::text_or_blank;
use crate::design_system::{AppDS, BOOLEAN_STYLE_CHECKBOX};

/// The checkbox demo.
pub struct CheckboxDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl CheckboxDemo {
    /// A checkbox demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for CheckboxDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A check box holds a Boolean that the user checks or unchecks: it is a \
             Boolean input, in the checkbox style.",
        );
        let showcase = ds.section(column.next(), "The check box");

        // Each of the check box's slots has a field of its own.
        let slots = ds.section(column.next(), "Slots");
        let row = ds.row(slots.next(), 16.0);
        let label = ds.text_field(row.next(), "label", "Label", "Remember me");
        let description = ds.text_field(
            row.next(),
            "description",
            "Description (a tooltip, for assistive technologies)",
            "Stay signed in on this device",
        );
        let row = ds.row(slots.next(), 16.0);
        let help = ds.text_field(row.next(), "help", "Help", "Don't, on a shared computer");
        let error = ds.text_field(row.next(), "error", "Error", "");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 24.0);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // Changing whether it is required replaces it, since that is fixed when it is
        // made.
        let input = ds.boolean_input(
            showcase.next(),
            BOOLEAN_STYLE_CHECKBOX,
            "remember",
            required.value() == Some(true),
            Some(false),
        );
        for (field, slot) in [
            (&label, input.label()),
            (&description, input.description()),
            (&help, input.help()),
            (&error, input.error()),
        ] {
            field.with_value(&mut |text| text_or_blank(slot, text));
        }
        input.set_enabled(enabled.value() == Some(true));

        // Asking whether the user changed it is what makes the presenter report it; the
        // value is the check box's own state.
        input.is_changed();
        let row = ds.row(showcase.next(), 8.0);
        if ds
            .sec_button(row.next(), "toggle", "Toggle it")
            .is_clicked()
        {
            // The application sets the value; the check box shows it.
            input.set_value(Some(input.value() != Some(true)));
        }
        ds.note(row.next(), &format!("Value: {:?}", input.value()));
    }
}
