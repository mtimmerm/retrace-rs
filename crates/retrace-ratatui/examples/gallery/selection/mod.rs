//! The `selectionGroup` and `selectionOption` interfaces: `radio`, `checklist`,
//! `tabs`, and `segmented`.
//!
//! Each style has the same three options; what is selected in each is shown below.
//! Only the check list allows more than one selection: in the others, the presenter
//! turns the previous selection off.  The options hold their own selected state, so the
//! demo needs no state.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 4] = ["radio", "checklist", "tabs", "segmented"];
const OPTIONS: [&str; 3] = ["Apple", "Banana", "Cherry"];

pub struct SelectionDemo;

impl Demo for SelectionDemo {
    fn iface(&self) -> &'static str {
        "selectionGroup"
    }

    fn blurb(&self) -> &'static str {
        "A selection group offers options; the user picks one, or several in a check list."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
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
            let group = ds.selection(showcase.next(), style, style);
            group.label().text(&format!("The {style}"));
            group.set_prop("gap", GalleryDS::prop(&gap.value()));
            for value in OPTIONS {
                // The first option starts selected; after that, each option keeps its
                // own state, and reports when the user changes it.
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
