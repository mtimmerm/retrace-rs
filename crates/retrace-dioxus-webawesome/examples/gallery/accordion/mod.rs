//! Expander groups: `<wa-accordion>`, whose expanders are `<wa-accordion-item>`s, in
//! the `accordion` style.
//!
//! An accordion of three sections shows which are expanded; buttons expand and collapse
//! them from the application's side.  The expanders hold their own state, so the demo
//! needs none.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    ACCORDION_PROP_APPEARANCE, ACCORDION_PROP_ICON_PLACEMENT, EXPANDER_GROUP_STYLE_ACCORDION,
};

use crate::common::GalleryDS;

const APPEARANCES: [&str; 4] = ["outlined", "filled", "filled-outlined", "plain"];
const PLACEMENTS: [&str; 2] = ["end", "start"];

/// The sections: each one's key, heading, and content.
const SECTIONS: [(&str, &str, &str); 3] = [
    (
        "shipping",
        "Shipping",
        "Orders ship within two business days.",
    ),
    (
        "returns",
        "Returns",
        "Return anything within 30 days for a full refund.",
    ),
    (
        "warranty",
        "Warranty",
        "Everything is covered for a year against defects.",
    ),
];

pub struct AccordionDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl AccordionDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for AccordionDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "An expander group is a set of expanders, each a heading that shows or hides \
             the content under it.  Unless the group allows more than one, expanding one \
             collapses the others.",
        );
        let showcase = ds.section(column.next(), "The accordion");
        // Reserve the accordion's place, with a container: it is built after the buttons
        // below it ("Build order isn't render order").
        let place = ds.column(showcase.next(), 0.0);
        let row = ds.row(showcase.next(), 8.0);
        let expand = ds
            .sec_button(row.next(), "expand", "Expand all")
            .is_clicked();
        let collapse = ds
            .sec_button(row.next(), "collapse", "Collapse all")
            .is_clicked();

        let props = ds.section(column.next(), "Properties");
        let multi = ds.checkbox_field(
            props.next(),
            "multi",
            "Allow more than one to be expanded",
            false,
        );
        let row = ds.row(props.next(), 16.0);
        let appearance = ds.choice_field(
            row.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "outlined",
        );
        let placement = ds.choice_field(row.next(), "placement", "Icon", &PLACEMENTS, "end");

        // Whether the group allows more than one expanded is a choice it is made with,
        // so changing it replaces the group, and its sections start collapsed again.
        let multi = multi.value() == Some(true);
        let group = ds.expander_group(place.next(), EXPANDER_GROUP_STYLE_ACCORDION, "faq", multi);
        group.set_str(
            ACCORDION_PROP_APPEARANCE,
            appearance.first_chosen(&APPEARANCES).unwrap_or("outlined"),
        );
        group.set_str(
            ACCORDION_PROP_ICON_PLACEMENT,
            placement.first_chosen(&PLACEMENTS).unwrap_or("end"),
        );
        let mut expanded = Vec::new();
        for (key, heading, content) in SECTIONS {
            let section = group.add(key);
            section.label().text(heading);
            ds.text(section.content(), content);
            // Whether each is expanded is its own state: the user changes it, and the
            // application can too.
            if expand {
                section.set_expanded(true);
            } else if collapse {
                section.set_expanded(false);
            }
            // Asking whether the user changed it is what makes the heading live.
            section.is_changed();
            if section.is_expanded() {
                expanded.push(heading);
            }
        }
        ds.note(
            showcase.next(),
            &format!("Expanded: {}", expanded.join(", ")),
        );
    }
}
