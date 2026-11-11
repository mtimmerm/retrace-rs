//! The `booleanInput` interface: `checkbox`, `switch`, and `toggle`.
//!
//! Shows the three styles, each with its own value, with buttons that set the values
//! from the application's side.  The inputs hold their own values, so the demo needs
//! no state.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

const STYLES: [&str; 3] = ["checkbox", "switch", "toggle"];
const DEFAULTS: [Option<bool>; 3] = [Some(false), Some(true), None];

pub struct BooleanInputDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl BooleanInputDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for BooleanInputDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A Boolean input holds true, false, or no value at all.",
        );
        let showcase = ds.section(column.next(), "Styles");
        // Reserve a place for the inputs: they come first in the showcase, but are
        // built after the buttons below them, which can change their values.
        let inputs = ds.column(showcase.next(), 1);

        // Buttons that change the values from the application's side.
        let row = ds.row(showcase.next(), 2);
        let all_true = ds.sec_button(row.next(), "all-true", "All true");
        let all_false = ds.sec_button(row.next(), "all-false", "All false");
        let clear = ds.sec_button(row.next(), "clear", "No values");
        let forced = if all_true {
            Some(Some(true))
        } else if all_false {
            Some(Some(false))
        } else if clear {
            Some(None)
        } else {
            None
        };

        let props = ds.section(column.next(), "Properties");
        let label_pos = ds.choice_field(
            props.next(),
            "label_pos",
            "Label position",
            &["top", "left", "right"],
            "right",
        );
        let row = ds.row(props.next(), 3);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);
        let help = ds.text_field(props.next(), "help", "Help text", "Help text goes below.");
        let error = ds.text_field(props.next(), "error", "Error text", "");

        // Now the inputs, configured by all of the above.
        let mut values = Vec::new();
        for (style, default_value) in STYLES.iter().zip(DEFAULTS) {
            let required = required.value() == Some(true);
            let input = ds.boolean_input(inputs.next(), style, style, required, default_value);
            input.label().text(&format!("The {style}"));
            input.help().text(&help.value());
            input.error().text(&error.value());
            input.set_enabled(enabled.value() == Some(true));
            let pos = GalleryDS::chosen(&*label_pos, &["top", "left", "right"]);
            input.set_prop("label_pos", pos.into());
            if let Some(value) = forced {
                input.set_value(value);
            }
            values.push(format!("{style} {:?}", input.value()));
        }
        ds.note(showcase.next(), &format!("Values: {}", values.join(", ")));
    }
}
