//! Tests of the pagination, rendered to HTML with `dioxus-ssr`.

use retrace_core::{DisplayControlExt, StandardDS, StandardElementDS};
use retrace_dioxus_webawesome::{PAGE_NUM_STYLE_PAGINATION, PAGINATION_PROP_FORMAT};

mod common;
use common::render;

#[test]
fn a_pagination_is_its_current_page_above_a_wa_pagination_numbered_from_one() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let pages = ds.page_num(site, PAGE_NUM_STYLE_PAGINATION, "results", 7, 2);
        pages.set_str(PAGINATION_PROP_FORMAT, "compact");
        pages.current_page().text("Page three");
        pages.prev_page().text("Page two");
        pages.is_changed();
    });
    // A page per item, and the zero-based page number 2 is the third page.  The other
    // pages' slots aren't shown.
    assert!(
        html.contains(
            "<div class=\"retrace-pagination\">Page three<wa-pagination data-retrace-id=\"1\" \
             total=\"7\" page-size=\"1\" page=\"3\" format=\"compact\"></wa-pagination></div>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_pagination_is_disabled_when_its_element_is_not_enabled() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let pages = ds.page_num(site, PAGE_NUM_STYLE_PAGINATION, "results", 3, 0);
        pages.set_enabled(false);
    });
    assert!(html.contains("page=\"1\" disabled=true"), "{html}");
    assert!(errors.is_empty(), "{errors:?}");
}
