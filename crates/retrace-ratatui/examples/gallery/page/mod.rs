//! The `page` interface: `pager` and `dots`.
//!
//! Both styles show one of a few pages, with their own controls for moving between
//! them; buttons move from the application's side too.

use parking_lot::Mutex;
use retrace::core::ChildPosition;
use retrace::mutex_refresh::refresh_lock;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const PAGES: [&str; 4] = [
    "Welcome!  This is the first page.",
    "The second page has a little more to say, but not much.",
    "Third of four.",
    "The last page.  Go back to the start?",
];

/// The demo's own state: the page that both styles show.  Each page component holds a
/// page number of its own, so the demo keeps the one they share and copies it into
/// them.
#[derive(Default)]
pub struct PageDemo {
    page: Mutex<usize>,
}

impl Demo for PageDemo {
    fn iface(&self) -> &'static str {
        "page"
    }

    fn blurb(&self) -> &'static str {
        "A page component shows one page at a time, and reports when the user turns it."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
        let showcase = ds.section(column.next(), "Styles, on the same page");
        // Reserve a place for the page components, which are built after the buttons
        // below them.
        let components = ds.column(showcase.next(), 1);

        // Changing the page through this lock asks for another build, which brings
        // everything built from the old page up to date.
        let mut page = refresh_lock(&self.page, site.context());

        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "prev", "Previous") && *page > 0 {
            *page.as_changed() -= 1;
        }
        if ds.sec_button(row.next(), "next", "Next") && *page + 1 < PAGES.len() {
            *page.as_changed() += 1;
        }

        for style in ["pager", "dots"] {
            // The page count and initial page are only used when the component is
            // created; `set_pages` moves it to the shared page.
            let pages = ds.pages(components.next(), style, style, PAGES.len(), *page);
            if pages.is_changed() {
                // The user turned this one: its page is the new shared page.
                *page.as_changed() = pages.page_number();
            } else {
                pages.set_pages(PAGES.len(), *page);
            }
            pages.current_page().text(PAGES[*page]);
        }
        ds.note(
            showcase.next(),
            &format!("Page {} of {}", *page + 1, PAGES.len()),
        );
    }
}
