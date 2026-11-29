//! Radio buttons: native `<input type="radio">`s in `<label>`s with Bulma's `radio`
//! class, the options of a selection group in the `radio` style.
//!
//! A group of flavors, of which the user picks one.  The group holds which one, so the
//! demo needs no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use crate::design_system::{AppDS, RADIO_GROUP_PROP_VERTICAL, SELECTION_GROUP_STYLE_RADIO};

/// The flavors: each one's value, and its label.
const FLAVORS: [(&str, &str); 3] = [
    ("vanilla", "Vanilla"),
    ("chocolate", "Chocolate"),
    ("strawberry", "Strawberry"),
];

/// The radio demo.
pub struct RadioDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl RadioDemo {
    /// A radio demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for RadioDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "Radio buttons are the options of a selection group, of which the user picks \
             one: checking one unchecks the others.",
        );
        let showcase = ds.section(column.next(), "The group");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 24.0);
        let vertical = ds.checkbox_field(row.next(), "vertical", "In a column", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Strawberry enabled", true);

        // One flavor at a time: selecting one turns the previous one off.
        let group = ds.selection(
            showcase.next(),
            SELECTION_GROUP_STYLE_RADIO,
            "flavor",
            false,
        );
        group.label().text("Flavor");
        group.set_bool(RADIO_GROUP_PROP_VERTICAL, vertical.value() == Some(true));
        for (value, label) in FLAVORS {
            let option = group.add_option(value, value == "vanilla");
            option.label().text(label);
            option.set_enabled(value != "strawberry" || enabled.value() == Some(true));
            // Asking whether the user changed it is what makes it live.
            option.is_changed();
        }
        let chosen = group.first_chosen(&FLAVORS.map(|(value, _)| value));
        ds.note(
            showcase.next(),
            &format!("Chosen: {}", chosen.unwrap_or("none")),
        );
    }
}
