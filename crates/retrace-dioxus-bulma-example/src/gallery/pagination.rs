//! Pagination: Bulma's `pagination`, a page number element in the `pagination` style.
//!
//! A list of results, a page of them at a time, with the pagination below them.  The
//! pagination holds the page number, and the page size choice holds the size, so the
//! demo needs no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use crate::design_system::{
    AppDS, PAGE_NUM_STYLE_PAGINATION, PAGINATION_PROP_ALIGNMENT, PAGINATION_PROP_ROUNDED,
    PAGINATION_PROP_SIZE,
};

/// The number of results.
const RESULTS: usize = 120;
/// The page sizes, which each divide [`RESULTS`].
const PAGE_SIZES: [&str; 3] = ["5", "10", "20"];
/// Where the pagination's links can be.
const ALIGNMENTS: [&str; 3] = ["left", "centered", "right"];
/// Bulma's sizes of a pagination.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The pagination demo.
pub struct PaginationDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl PaginationDemo {
    /// A pagination demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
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
             the others.  The application's page numbers start at 0; the pagination's, at \
             1.",
        );
        let showcase = ds.section(column.next(), "The results");
        let pages_place = showcase.next();

        let props = ds.section(column.next(), "Properties");
        let size_choice =
            ds.choice_field(props.next(), "page-size", "Page size", &PAGE_SIZES, "10");
        let alignment =
            ds.choice_field(props.next(), "alignment", "Alignment", &ALIGNMENTS, "left");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");
        let row = ds.row(props.next(), 24.0);
        let rounded = ds.checkbox_field(row.next(), "rounded", "Rounded", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        let page_size: usize = size_choice
            .first_chosen(&PAGE_SIZES)
            .and_then(|size| size.parse().ok())
            .unwrap_or(10);
        let pages = ds.page_num(
            pages_place,
            PAGE_NUM_STYLE_PAGINATION,
            "results",
            RESULTS / page_size,
            0,
        );
        // The page count only applies when the pagination is made: when the page size
        // changes, the current page moves to the page with its first result on it.  The
        // old page size is the one that made the old count.
        if pages.page_count() != RESULTS / page_size {
            let first = pages.page_number() * (RESULTS / pages.page_count());
            pages.set_pages(RESULTS / page_size, first / page_size);
        }
        pages.set_str(
            PAGINATION_PROP_ALIGNMENT,
            alignment.first_chosen(&ALIGNMENTS).unwrap_or("left"),
        );
        pages.set_str(
            PAGINATION_PROP_SIZE,
            size.first_chosen(&SIZES).unwrap_or("normal"),
        );
        pages.set_bool(PAGINATION_PROP_ROUNDED, rounded.value() == Some(true));
        pages.set_enabled(enabled.value() == Some(true));
        // Asking whether the user changed the page is what makes it live.
        pages.is_changed();

        // The current page's results.
        let start = pages.page_number() * page_size;
        let results = ds.column(pages.current_page(), 4.0);
        for number in start + 1..=start + page_size {
            results
                .next()
                .text(&format!("Result {number} of {RESULTS}"));
        }
    }
}
