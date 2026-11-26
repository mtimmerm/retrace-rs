//! Selection groups: native radio buttons, in the `radio` style, and a `<wa-radio-group>`
//! of `<wa-radio>` buttons, in the `segmented` style.
//!
//! A group of the chosen style shows what is selected; a button selects an option from
//! the application's side.  The group holds what is selected, so the demo needs no
//! state.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    RADIO_GROUP_PROP_ORIENTATION, RADIO_GROUP_PROP_SIZE, SEGMENTED_GROUP_PROP_ORIENTATION,
    SEGMENTED_GROUP_PROP_SIZE, SELECTION_GROUP_STYLE_RADIO, SELECTION_GROUP_STYLE_SEGMENTED,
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
        // Reserve the group's place, with a container: it is built after the controls
        // that configure it ("Build order isn't render order").
        let place = ds.column(showcase.next(), 0.0);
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
        let group = ds.selection(place.next(), style, "flavor", false);
        group.label().text("Flavor");
        // The radio group is native, and the segmented group is Web Awesome's: each
        // widget has property constants of its own, even where their names are the
        // same.
        let (orientation_prop, size_prop) = if style == SELECTION_GROUP_STYLE_RADIO {
            (RADIO_GROUP_PROP_ORIENTATION, RADIO_GROUP_PROP_SIZE)
        } else {
            (SEGMENTED_GROUP_PROP_ORIENTATION, SEGMENTED_GROUP_PROP_SIZE)
        };
        group.set_str(
            orientation_prop,
            orientation
                .first_chosen(&ORIENTATIONS)
                .unwrap_or("vertical"),
        );
        group.set_str(size_prop, size.first_chosen(&SIZES).unwrap_or("m"));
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
