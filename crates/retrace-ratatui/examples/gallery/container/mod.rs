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
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

const STYLES: [&str; 5] = ["row", "col", "stack", "box", "panel"];
const PLACEMENTS: [&str; 3] = ["start", "center", "end"];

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
        frame.init_prop("width", 50.into());
        frame.init_prop("height", 7.into());

        // The controls, which are rendered below the frame.
        let props = ds.section(column.next(), "Properties");
        let style = ds.choice_field(props.next(), "style", "Style", &STYLES, STYLES[0]);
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
        let container = ds.container(frame.content(), GalleryDS::chosen(&*style, &STYLES));
        container.title().text(&title.value());
        container.init_prop("width", ",".into()); // Fill the frame, so that the
        container.init_prop("height", ",".into()); // properties have space to work in.
        container.set_prop("gap", gap.value().into());
        container.set_prop("justify", GalleryDS::chosen(&*justify, &PLACEMENTS).into());
        container.set_prop("align", GalleryDS::chosen(&*align, &PLACEMENTS).into());
        container.set_prop("padding", GalleryDS::prop(&padding.value()));
        container.set_prop("margins", GalleryDS::prop(&margins.value()));
        let children = container.content().fragment();
        for (i, label) in ["First", "Second", "Third"].iter().enumerate() {
            // Buttons, so that the children are easy to tell apart.
            let button = ds.button(children.next(), "secondary", &format!("child{i}"));
            button.label().text(label);
            button.is_clicked();
        }
    }
}
