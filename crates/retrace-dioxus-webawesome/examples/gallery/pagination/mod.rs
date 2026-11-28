//! Pagination: `<wa-pagination>`, in the `pagenum` style `pagination`.
//!
//! A list of results, a page of them at a time, with the pagination below them.  The
//! pagination holds the page number, and the page size choice holds the size, so the
//! demo needs no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};
use retrace_dioxus_webawesome::{
    PAGE_NUM_STYLE_PAGINATION, PAGINATION_PROP_APPEARANCE, PAGINATION_PROP_FORMAT,
    PAGINATION_PROP_WITH_EDGES,
};

use crate::common::GalleryDS;

/// The number of results.
const RESULTS: usize = 120;
/// The page sizes, which each divide [`RESULTS`].
const PAGE_SIZES: [&str; 3] = ["5", "10", "20"];
const FORMATS: [&str; 2] = ["standard", "compact"];
const APPEARANCES: [&str; 3] = ["outlined", "filled", "plain"];

pub struct PaginationDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl PaginationDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for PaginationDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A pagination shows one page of content at a time, with buttons for going to \
             the others.  The application's page numbers start at 0; the pagination's, \
             at 1.",
        );
        let showcase = ds.section(column.next(), "The results");
        let pages_place = showcase.next();

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let size = ds.choice_field(row.next(), "size", "Page size", &PAGE_SIZES, "10");
        let format = ds.choice_field(row.next(), "format", "Format", &FORMATS, "standard");
        let appearance = ds.choice_field(
            row.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "outlined",
        );
        let row = ds.row(props.next(), 16.0);
        let edges = ds.checkbox_field(row.next(), "edges", "First and last buttons", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        let size: usize = size
            .first_chosen(&PAGE_SIZES)
            .and_then(|size| size.parse().ok())
            .unwrap_or(10);
        let pages = ds.page_num(
            pages_place,
            PAGE_NUM_STYLE_PAGINATION,
            "results",
            RESULTS / size,
            0,
        );
        // The page count only applies when the pagination is made: when the page size
        // changes, the current page moves to the page with its first result on it.  The
        // old page size is the one that made the old count.
        if pages.page_count() != RESULTS / size {
            let first = pages.page_number() * (RESULTS / pages.page_count());
            pages.set_pages(RESULTS / size, first / size);
        }
        pages.set_str(
            PAGINATION_PROP_FORMAT,
            format.first_chosen(&FORMATS).unwrap_or("standard"),
        );
        pages.set_str(
            PAGINATION_PROP_APPEARANCE,
            appearance.first_chosen(&APPEARANCES).unwrap_or("outlined"),
        );
        pages.set_bool(PAGINATION_PROP_WITH_EDGES, edges.value() == Some(true));
        pages.set_enabled(enabled.value() == Some(true));
        // Asking whether the user changed the page is what makes it live ("Asking is
        // listening").
        pages.is_changed();

        // The current page's results.
        let start = pages.page_number() * size;
        let results = ds.column(pages.current_page(), 4.0);
        for number in start + 1..=start + size {
            results
                .next()
                .text(&format!("Result {number} of {RESULTS}"));
        }
    }
}
