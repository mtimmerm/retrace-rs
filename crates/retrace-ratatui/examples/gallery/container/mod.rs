//! The `container` interface: `row`, `col`, `stack`, `box`, and `panel`.
//!
//! One container of the chosen style holds three children; its layout properties
//! (`gap`, `justify`, `align`, `padding`, and `margins`) can be changed to see what
//! each does.  The row, column, and stack come with the host; the box and panel are
//! default widgets.
//!
//! This demo needs no state of its own: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::{DisplayControlExt, SelectionControlExt, StandardDS};

use crate::common::GalleryDS;

const STYLES: [&str; 5] = ["row", "col", "stack", "box", "panel"];
const PLACEMENTS: [&str; 3] = ["start", "center", "end"];

const DEFAULT_STYLE: &str = "row";
const DEFAULT_GAP: f64 = 1.0;
const DEFAULT_JUSTIFY: &str = "start";
const DEFAULT_ALIGN: &str = "start";
const DEFAULT_PADDING: &str = "";
const DEFAULT_MARGINS: &str = "";
const DEFAULT_TITLE: &str = "Title";

pub struct ContainerDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl ContainerDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ContainerDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A container lays its children out: in a row, a column, a stack, or a border.",
        );

        // A fixed-size frame for the container under demonstration, so that there is
        // free space for the justification and alignment to place the children in.
        // The frame reserves the container's place; the container itself is made
        // below, once the controls that configure it have been read.
        let showcase = ds.section(column.next(), "The container");
        let frame = ds.container(showcase.next(), "box");
        frame.init_number("width", 50.0);
        frame.init_number("height", 7.0);

        // The controls, which are rendered below the frame.
        let props = ds.section(column.next(), "Properties");
        let style = ds.choice_field(props.next(), "style", "Style", &STYLES, DEFAULT_STYLE);
        let row = ds.row(props.next(), 3);
        let justify = ds.choice_field(
            row.next(),
            "justify",
            "Justify",
            &PLACEMENTS,
            DEFAULT_JUSTIFY,
        );
        let align = ds.choice_field(row.next(), "align", "Align", &PLACEMENTS, DEFAULT_ALIGN);
        let gap = ds.spinner_field(row.next(), "gap", "Gap", 0.0, 10.0, DEFAULT_GAP);
        let row = ds.row(props.next(), 3);
        let padding = ds.text_field(row.next(), "padding", "Padding", DEFAULT_PADDING);
        let margins = ds.text_field(row.next(), "margins", "Margins", DEFAULT_MARGINS);
        let title = ds.text_field(row.next(), "title", "Title (box and panel)", DEFAULT_TITLE);

        // Now that everything it depends on is known, put the container in the frame.
        // A choice group always has a choice, but falling back to the default costs
        // nothing.
        let style = style.first_chosen(&STYLES).unwrap_or(DEFAULT_STYLE);
        let justify = justify.first_chosen(&PLACEMENTS).unwrap_or(DEFAULT_JUSTIFY);
        let align = align.first_chosen(&PLACEMENTS).unwrap_or(DEFAULT_ALIGN);
        // Choosing another style replaces the container, and so its children: a
        // standard control is only reused at its site if its style is the same.
        let container = ds.container(frame.content(), style);
        title.with_value(&mut |title| container.title().text(title));
        container.init_str("width", ","); // Fill the frame, so that the
        container.init_str("height", ","); // properties have space to work in.
        container.set_number("gap", gap.value());
        container.set_str("justify", justify);
        container.set_str("align", align);
        padding.with_value(&mut |padding| container.set_trimmed("padding", padding));
        margins.with_value(&mut |margins| container.set_trimmed("margins", margins));
        let children = container.content().fragment();
        for (i, label) in ["First", "Second", "Third"].iter().enumerate() {
            // Buttons, so that the children are easy to tell apart.
            let button = ds.button(children.next(), "secondary", &format!("child{i}"));
            button.label().text(label);
            button.is_clicked();
        }
    }
}
