//! Dividers: `<wa-divider>`, in the `display` styles `divider-h` and `divider-v`.
//!
//! A horizontal divider between paragraphs, and a vertical one between the items of a
//! row, with the label that is typed.  The demo needs no state: everything it shows
//! comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus::PROP_STYLE;
use retrace_dioxus_webawesome::{
    DISPLAY_STYLE_DIVIDER_H, DISPLAY_STYLE_DIVIDER_V, DIVIDER_PROP_LABEL_PLACEMENT,
    DIVIDER_PROP_TEXT,
};

use crate::common::GalleryDS;

const PLACEMENTS: [&str; 3] = ["start", "center", "end"];

pub struct DividerDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl DividerDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for DividerDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A divider is a line that separates the elements around it: horizontal, or \
             vertical.  A display element has no content, so its label is a property.",
        );
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let text = ds.text_field(row.next(), "text", "Label", "or");
        let placement = ds.choice_field(
            row.next(),
            "placement",
            "Label placement",
            &PLACEMENTS,
            "center",
        );
        let placement = placement.first_chosen(&PLACEMENTS).unwrap_or("center");

        ds.text(showcase.next(), "Sign in with your email address");
        let horizontal = ds.display(showcase.next(), DISPLAY_STYLE_DIVIDER_H);
        text.with_value(&mut |text| horizontal.set_str(DIVIDER_PROP_TEXT, text));
        horizontal.set_str(DIVIDER_PROP_LABEL_PLACEMENT, placement);
        ds.text(showcase.next(), "Sign in with a passkey");

        // A vertical divider takes the height of the row it is in.  The standard row
        // has no height of its own, so this row is a `div` with a style of its own.
        let row = ds.container(showcase.next(), "div");
        row.init_str(
            PROP_STYLE,
            "display: flex; gap: 1rem; align-items: center; height: 3rem",
        );
        let cells = row.content().fragment();
        ds.text(cells.next(), "Left");
        let vertical = ds.display(cells.next(), DISPLAY_STYLE_DIVIDER_V);
        text.with_value(&mut |text| vertical.set_str(DIVIDER_PROP_TEXT, text));
        ds.text(cells.next(), "Right");
    }
}
