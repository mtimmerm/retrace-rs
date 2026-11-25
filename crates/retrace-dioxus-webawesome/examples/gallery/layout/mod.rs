//! The standard containers that the Dioxus presenter has of its own: `row`, `col`, and
//! `stack`, laid out by the browser.
//!
//! One container of the chosen style holds three children, in a frame with room to
//! spare; its layout properties (`gap`, `justify`, and `align`) can be changed to see
//! what each does.
//!
//! This demo needs no state of its own: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus::{PROP_ALIGN, PROP_CLASS, PROP_GAP, PROP_JUSTIFY};
use retrace_dioxus_webawesome::BUTTON_STYLE_NEUTRAL_M;

use crate::common::GalleryDS;

const STYLES: [&str; 3] = ["row", "col", "stack"];
/// Values of CSS `justify-content` (`justify-items`, for a stack).
const JUSTIFY: [&str; 4] = ["start", "center", "end", "space-between"];
/// Values of CSS `align-items`.
const ALIGN: [&str; 4] = ["stretch", "start", "center", "end"];

pub struct LayoutDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl LayoutDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for LayoutDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A standard container lays its children out: in a row, in a column, or \
             stacked on top of each other.",
        );

        // A fixed-size frame for the container under demonstration, so that there is
        // free space for the justification and alignment to place the children in.
        // The frame reserves the container's place; the container itself is made below,
        // once the controls that configure it have been read.
        let showcase = ds.section(column.next(), "The container");
        let frame = ds.container(showcase.next(), "div");
        frame.init_str(PROP_CLASS, "gallery-frame");

        // The controls, which are rendered below the frame.
        let props = ds.section(column.next(), "Properties");
        let style = ds.choice_field(props.next(), "style", "Style", &STYLES, "row");
        let justify = ds.choice_field(props.next(), "justify", "Justify", &JUSTIFY, "start");
        let align = ds.choice_field(props.next(), "align", "Align", &ALIGN, "stretch");
        let gap = ds.number_field(props.next(), "gap", "Gap (pixels)", 0.0, 64.0, 8.0);

        // Now that everything it depends on is known, put the container in the frame.
        // A choice group always has a choice, but falling back to the default costs
        // nothing.  Choosing another style replaces the container, and so its children:
        // a standard control is only reused at its site if its style is the same
        // ("Identity is the site").
        let container = ds.container(
            frame.content(),
            style.first_chosen(&STYLES).unwrap_or("row"),
        );
        container.init_str(PROP_CLASS, "gallery-fill");
        container.set_number(PROP_GAP, gap.value());
        container.set_str(
            PROP_JUSTIFY,
            justify.first_chosen(&JUSTIFY).unwrap_or("start"),
        );
        container.set_str(PROP_ALIGN, align.first_chosen(&ALIGN).unwrap_or("stretch"));
        let children = container.content().fragment();
        for (i, label) in ["First", "Second", "Third child"].iter().enumerate() {
            // Buttons, so that the children are easy to tell apart.
            let button = ds.button(
                children.next(),
                BUTTON_STYLE_NEUTRAL_M,
                &format!("child{i}"),
            );
            button.label().text(label);
            button.is_clicked();
        }
    }
}
