//! Selection groups: `<wa-radio-group>`, whose options are `<wa-radio>`s, in the
//! `radio` and `segmented` styles.
//!
//! A group of the chosen style shows what is selected; a button selects an option from
//! the application's side.  The group holds what is selected, so the demo needs no
//! state.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    RADIO_GROUP_PROP_ORIENTATION, RADIO_GROUP_PROP_SIZE, SELECTION_GROUP_STYLE_RADIO,
    SELECTION_GROUP_STYLE_SEGMENTED,
};

use crate::common::GalleryDS;

const STYLES: [&str; 2] = [SELECTION_GROUP_STYLE_RADIO, SELECTION_GROUP_STYLE_SEGMENTED];
const ORIENTATIONS: [&str; 2] = ["vertical", "horizontal"];
const SIZES: [&str; 3] = ["s", "m", "l"];
const FLAVORS: [&str; 3] = ["Vanilla", "Chocolate", "Strawberry"];

pub struct SelectionDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl SelectionDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for SelectionDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A selection group's options are each selected or not; in a radio group, \
             selecting one turns the others off.",
        );
        let showcase = ds.section(column.next(), "The group");
        // Reserve the group's place; it is built after the controls that configure it.
        let place = showcase.next();
        let row = ds.row(showcase.next(), 8.0);
        let pick = ds
            .sec_button(row.next(), "pick", "Pick strawberry")
            .is_clicked();

        let props = ds.section(column.next(), "Properties");
        let style = ds.choice_field(props.next(), "style", "Style", &STYLES, "radio");
        let row = ds.row(props.next(), 16.0);
        let orientation = ds.choice_field(
            row.next(),
            "orientation",
            "Orientation",
            &ORIENTATIONS,
            "vertical",
        );
        let size = ds.choice_field(row.next(), "size", "Size", &SIZES, "m");
        let enabled = ds.checkbox_field(props.next(), "enabled", "Enabled", true);

        let style = style.first_chosen(&STYLES).unwrap_or("radio");
        // One flavor at a time: selecting one turns the previous one off.  Choosing
        // another style replaces the group, and its options start over.
        let group = ds.selection(place, style, "flavor", false);
        group.label().text("Flavor");
        group.set_str(
            RADIO_GROUP_PROP_ORIENTATION,
            orientation
                .first_chosen(&ORIENTATIONS)
                .unwrap_or("vertical"),
        );
        group.set_str(
            RADIO_GROUP_PROP_SIZE,
            size.first_chosen(&SIZES).unwrap_or("m"),
        );
        for flavor in FLAVORS {
            let option = group.add_option(flavor, flavor == "Vanilla");
            option.label().text(flavor);
            option.set_enabled(enabled.value() == Some(true));
            // The application selects an option with `set_value`: in a group that
            // allows one, that doesn't turn the others off, so the demo does.
            if pick {
                option.set_value(flavor == "Strawberry");
            }
            option.is_changed();
        }
        let selected = group.get_selection();
        ds.note(
            showcase.next(),
            &format!("Selected: {}", selected.join(", ")),
        );
    }
}
