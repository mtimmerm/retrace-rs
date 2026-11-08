//! The `page` interface: `pager` and `dots`.
//!
//! Both styles show one of a few pages, with their own controls for moving between
//! them; buttons move from the application's side too.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const PAGES: [&str; 4] = [
    "Welcome!  This is the first page.",
    "The second page has a little more to say, but not much.",
    "Third of four.",
    "The last page.  Go back to the start?",
];

struct State {
    /// The current page, zero-based, shared by both styles.
    page: usize,
}

pub struct PageDemo {
    state: Mutex<State>,
}

impl Default for PageDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State { page: 0 }),
        }
    }
}

impl Demo for PageDemo {
    fn iface(&self) -> &'static str {
        "page"
    }

    fn blurb(&self) -> &'static str {
        "A page component shows one page at a time, and reports when the user turns it."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ds.section(column.next(), "Styles, on the same page");
        for style in ["pager", "dots"] {
            // The page count and the initial page are set when the component is
            // created; afterwards `set_pages` keeps it on the application's page.
            let pages = ds.pages(showcase.next(), style, style, PAGES.len(), st.page);
            if pages.is_changed() {
                st.page = pages.page_number();
                GalleryDS::refresh(site); // The other style must follow.
            } else {
                pages.set_pages(PAGES.len(), st.page);
            }
            pages.current_page().text(PAGES[st.page]);
        }
        ds.note(
            showcase.next(),
            &format!("Page {} of {}", st.page + 1, PAGES.len()),
        );
        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "prev", "Previous") && st.page > 0 {
            st.page -= 1;
        }
        if ds.sec_button(row.next(), "next", "Next") && st.page + 1 < PAGES.len() {
            st.page += 1;
        }
    }
}
