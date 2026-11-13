//! The `selectionGroup` and `selectionOption` interfaces: `radio`, `checklist`,
//! `tabs`, and `segmented`.
//!
//! Each style has the same three options; what is selected in each is shown below.
//! Only the check list allows more than one selection: in the others, selecting an
//! option turns the previous selection off.  The options hold their own selected state, so the
//! demo needs no state.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::{DisplayControlExt, SelectionControlExt, StandardDS};

use crate::common::GalleryDS;

const STYLES: [&str; 4] = ["radio", "checklist", "tabs", "segmented"];
const OPTIONS: [&str; 3] = ["Apple", "Banana", "Cherry"];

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
        let column = site.fragment();
        ds.note(
            column.next(),
            "A selection group offers options; the user picks one, or several in a check list.",
        );
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let gap = ds.text_field(
            props.next(),
            "gap",
            "Gap (blank for each style's default)",
            "",
        );
        let enabled = ds.checkbox_field(props.next(), "enabled", "Enabled", true);

        let mut selections = Vec::new();
        for style in STYLES {
            // Only a check list allows several selections; in the other styles,
            // selecting an option turns the previous one off.  The style is how it
            // looks, and `multi` how it behaves, so they must agree.
            let multi = style == "checklist";
            let group = ds.selection(showcase.next(), style, style, multi);
            group.label().text(&format!("The {style}"));
            gap.with_value(&mut |gap| group.set_trimmed("gap", gap));
            for value in OPTIONS {
                // The first option starts selected; after that, each option keeps its
                // own state, and reports when the user changes it.  Options are
                // identified by their values, not their order, so the same option is
                // found again on every build.
                let option = group.add_option(value, value == OPTIONS[0]);
                option.label().text(value);
                option.set_enabled(enabled.value() == Some(true));
            }
            // What is selected, read once all the options have been added.
            selections.push(format!("{style} {:?}", group.get_selection()));
        }
        ds.note(
            showcase.next(),
            &format!("Selected: {}", selections.join(", ")),
        );
    }
}
