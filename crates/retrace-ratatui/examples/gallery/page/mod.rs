//! The `page` interface: `pager` and `dots`.
//!
//! Both styles show one of a few pages, with their own controls for moving between
//! them; buttons move from the application's side too.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace::components::{
    BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate, EncapsulatedComponent,
};
use retrace::core::ChildPosition;
use retrace::mutex_refresh::refresh_lock;
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

const PAGES: [&str; 4] = [
    "Welcome!  This is the first page.",
    "The second page has a little more to say, but not much.",
    "Third of four.",
    "The last page.  Go back to the start?",
];

/// The page demo: a factory that puts a [`PageDemoInstance`] at a site.
/// The factory is shared, so the demo's own state belongs to the instance, which
/// lives at the site.
pub struct PageDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl PageDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for PageDemo {
    /// Reuse the instance already at the site, or make a new one.
    ///
    /// This factory is shared, so it can't hold the demo's state: the instance it puts
    /// at the site does, and lives as long as the site keeps it (see "Components are
    /// objects" in `common.rs`).  `reuse_or_set` is how a site keeps what is already
    /// there ("Sites, not a virtual DOM").
    fn at(&self, site: &dyn ChildPosition) {
        site.reuse_or_set(
            |old: &PageDemoInstance| {
                // The same kind of node is already here: keep it, with its state, and
                // mark it to be built again.
                old.base.reset();
                true
            },
            |ctx| PageDemoInstance {
                base: ComponentBase::new(ctx.clone()),
                ds: self.ds.clone(),
                page: Mutex::new(0),
            },
        );
    }
}

/// An instance of the page demo, at its site: a component node, with the state
/// that no control holds.
#[delegate_trait(ComponentImplDelegate)]
pub struct PageDemoInstance {
    base: ComponentBase,
    ds: Arc<GalleryDS>,
    /// The demo's own state: the page that both styles show.  Each page component holds
    /// a page number of its own, so the demo keeps the one they share and copies it
    /// into them.
    page: Mutex<usize>,
}

impl ComponentImpl for PageDemoInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    /// Build the demo into the instance's own site.
    fn build(&self, site: &dyn ChildPosition) -> BuildResult {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "A page component shows one page at a time, and reports when the user turns it.",
        );
        let showcase = ds.section(column.next(), "Styles, on the same page");
        // Reserve a place for the page components, which are built after the buttons
        // below them.
        let components = ds.column(showcase.next(), 1);

        // Changing the page through this lock asks for another build, which brings
        // everything built from the old page up to date.
        let mut page = refresh_lock(&self.page, site.context());

        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "prev", "Previous").is_clicked() && *page > 0 {
            *page.as_changed() -= 1;
        }
        if ds.sec_button(row.next(), "next", "Next").is_clicked() && *page + 1 < PAGES.len() {
            *page.as_changed() += 1;
        }

        for style in ["pager", "dots"] {
            // The page count and initial page are only used when the component is
            // created ("Defaults only apply once"); `set_pages` moves it to the
            // shared page.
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
        Ok(())
    }
}
