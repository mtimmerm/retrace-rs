//! Page layout: Bulma's `section`, `container`, and `footer`, in the container styles of
//! those names.
//!
//! A section, holding a container, holding a heading and a paragraph, and a footer,
//! below it, in a frame that stands in for a page.  The demo needs no state: everything
//! it shows comes from its controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt, SiteRef, StandardDS,
};
use retrace_dioxus::PROP_CLASS;

use crate::design_system::{
    AppDS, CONTAINER_PROP_WIDTH, CONTAINER_STYLE_CONTAINER, CONTAINER_STYLE_FOOTER,
    CONTAINER_STYLE_H3, CONTAINER_STYLE_PARA, CONTAINER_STYLE_SECTION, SECTION_PROP_SIZE,
};

/// Bulma's sizes of a section's padding.
const SECTION_SIZES: [&str; 3] = ["normal", "medium", "large"];
/// Some of Bulma's container widths, and `default`.
const WIDTHS: [&str; 4] = ["default", "fluid", "max-tablet", "max-desktop"];

/// The page layout demo.
pub struct PageLayoutDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl PageLayoutDemo {
    /// A page layout demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for PageLayoutDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A section spaces a part of a page from the others; a container centers its \
             content, no wider than the window's breakpoint allows; and a footer ends the \
             page.  The dashed frame stands in for the page.",
        );
        let showcase = ds.section(column.next(), "A page");

        let props = ds.section(column.next(), "Properties");
        let section_size = ds.choice_field(
            props.next(),
            "section",
            "Section padding",
            &SECTION_SIZES,
            "normal",
        );
        let width = ds.choice_field(props.next(), "width", "Container width", &WIDTHS, "default");

        let frame = ds.container(showcase.next(), "div");
        frame.init_str(PROP_CLASS, "app-frame");
        let page = frame.content().fragment();
        let section = ds.container(page.next(), CONTAINER_STYLE_SECTION);
        section.set_str(
            SECTION_PROP_SIZE,
            section_size
                .first_chosen(&SECTION_SIZES)
                .unwrap_or("normal"),
        );
        let container = ds.container(section.content(), CONTAINER_STYLE_CONTAINER);
        match width.first_chosen(&WIDTHS).unwrap_or("default") {
            "default" => container.set_prop(CONTAINER_PROP_WIDTH, PropValue::Null),
            width => container.set_str(CONTAINER_PROP_WIDTH, width),
        }
        let parts = container.content().fragment();
        ds.container(parts.next(), CONTAINER_STYLE_H3)
            .content()
            .text("A section");
        ds.container(parts.next(), CONTAINER_STYLE_PARA)
            .content()
            .text(
                "Its container holds this heading and paragraph, centered in the section, no \
             wider than the container's width.",
            );
        ds.container(page.next(), CONTAINER_STYLE_FOOTER)
            .content()
            .text("The footer, at the end of the page.");
    }
}
