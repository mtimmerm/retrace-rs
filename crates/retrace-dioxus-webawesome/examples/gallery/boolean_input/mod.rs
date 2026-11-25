//! Boolean inputs: a native check box, in the `checkbox` style, and `<wa-switch>`, in
//! the `switch` style.
//!
//! A check box and a switch, side by side, show their values; buttons set them from the
//! application's side.  The inputs hold their own values, so the demo needs no state.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    BOOLEAN_INPUT_STYLE_CHECKBOX, BOOLEAN_INPUT_STYLE_SWITCH, CHECKBOX_PROP_SIZE, SWITCH_PROP_SIZE,
};

use crate::common::GalleryDS;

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
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A Boolean input is on or off: a check box, or a switch.",
        );
        let showcase = ds.section(column.next(), "Styles");
        // Reserve the inputs' place; they are built after the controls that configure
        // them ("Build order isn't render order").
        let inputs = ds.row(showcase.next(), 32.0);
        let buttons = ds.row(showcase.next(), 8.0);
        let on = ds.sec_button(buttons.next(), "on", "Turn on").is_clicked();
        let off = ds
            .sec_button(buttons.next(), "off", "Turn off")
            .is_clicked();

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let help = ds.text_field(row.next(), "help", "Help", "");
        let size = ds.choice_field(row.next(), "size", "Size", &["s", "m", "l"], "m");
        let enabled = ds.checkbox_field(props.next(), "enabled", "Enabled", true);
        let size = size.first_chosen(&["s", "m", "l"]).unwrap_or("m");

        let styles = [
            (
                BOOLEAN_INPUT_STYLE_CHECKBOX,
                "Remember me",
                CHECKBOX_PROP_SIZE,
            ),
            (
                BOOLEAN_INPUT_STYLE_SWITCH,
                "Notifications",
                SWITCH_PROP_SIZE,
            ),
        ];
        let mut values = Vec::new();
        for (style, label, size_prop) in styles {
            let input = ds.boolean_input(inputs.next(), style, style, false, Some(false));
            input.label().text(label);
            help.with_value(&mut |help| {
                if help.is_empty() {
                    input.help().blank();
                } else {
                    input.help().text(help);
                }
            });
            input.set_str(size_prop, size);
            input.set_enabled(enabled.value() == Some(true));
            // The application changes the value with `set_value`; the user's changes
            // arrive as the input's own state, which `value` reads.
            if on {
                input.set_value(Some(true));
            } else if off {
                input.set_value(Some(false));
            }
            input.is_changed();
            values.push(format!("{style}: {}", input.value() == Some(true)));
        }
        ds.note(showcase.next(), &values.join(", "));
    }
}
