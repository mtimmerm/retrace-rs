//! Pages: paginated content.
//!
//! With their implementation based on the element protocol: the element interfaces whose
//! elements support the control, and the components and nodes that implement it.
//!
//! See the crate documentation for an overview.

use std::sync::{Arc, Weak};

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;

use super::common::number;
use super::{
    DisplayControl, PROP_ENABLED, PROP_ID, PROP_PAGE_COUNT, PROP_PAGE_NUMBER, SLOT_CURRENT_PAGE,
    SLOT_NEXT_PAGE, SLOT_PREV_PAGE,
};
use crate::core::SiteRef;
use crate::element::{ElementNodeBase, ElementNodeImpl, ElementNodeImplDelegate};
use crate::inerts::{InertComponent, InertControl, InertLocation};
use crate::prop_value::PropValue;
use crate::protocol::INPUT_VALUE;

/// Control interface for a paginated UI.
///
/// Page numbers are zero-based.
pub trait PageNumControl: DisplayControl {
    /// Set the number of available pages and the current page number.
    ///
    /// The current page is *moved* to its new page number.  Calling this method doesn't
    /// affect the current page display.  It just changes the presentation of *which*
    /// page it is.
    ///
    /// * `page_count`: number of pages.  Must be >= 1.
    /// * `page_number`: current page number.  Must be < `page_count`.
    fn set_pages(&self, page_count: usize, page_number: usize);

    /// Get the current page count.
    fn page_count(&self) -> usize;

    /// Get the current page number.
    fn page_number(&self) -> usize;

    /// Set the current page number.
    ///
    /// * `page_number`: new page number.  This will be clamped into range if it is less
    ///   than 0 or not less than [`page_count`](Self::page_count), which is why it is
    ///   signed: the caller may simply add or subtract from the current page number.
    fn change_page(&self, page_number: isize);

    /// Get the site of the current page contents.
    fn current_page(&self) -> SiteRef<'_>;

    /// Get the site of the previous page's contents.  Many implementations won't display
    /// this, but some will use it to show a smooth transition when changing pages.
    fn prev_page(&self) -> SiteRef<'_>;

    /// Get the site of the next page's contents.  Many implementations won't display
    /// this, but some will use it to show a smooth transition when changing pages.
    fn next_page(&self) -> SiteRef<'_>;

    /// Determine whether or not the current page number has been changed by the user.
    fn is_changed(&self) -> bool;

    /// Set the pagination controls to a specific enabled/disabled state.
    fn set_enabled(&self, enabled: bool);
}

/// Every [`DelegateProvider`] whose delegate target is a `PageNumControl` is a `PageNumControl`
/// itself: the calls are forwarded to the target.
impl<T> PageNumControl for T
where
    T: DelegateProvider,
    T::Target: PageNumControl,
{
    #[inline]
    fn set_pages(&self, page_count: usize, page_number: usize) {
        self.delegate_ref().set_pages(page_count, page_number)
    }

    #[inline]
    fn page_count(&self) -> usize {
        self.delegate_ref().page_count()
    }

    #[inline]
    fn page_number(&self) -> usize {
        self.delegate_ref().page_number()
    }

    #[inline]
    fn change_page(&self, page_number: isize) {
        self.delegate_ref().change_page(page_number)
    }

    #[inline]
    fn current_page(&self) -> SiteRef<'_> {
        self.delegate_ref().current_page()
    }

    #[inline]
    fn prev_page(&self) -> SiteRef<'_> {
        self.delegate_ref().prev_page()
    }

    #[inline]
    fn next_page(&self) -> SiteRef<'_> {
        self.delegate_ref().next_page()
    }

    #[inline]
    fn is_changed(&self) -> bool {
        self.delegate_ref().is_changed()
    }

    #[inline]
    fn set_enabled(&self, enabled: bool) {
        self.delegate_ref().set_enabled(enabled)
    }
}

impl PageNumControl for InertControl {
    fn set_pages(&self, page_count: usize, page_number: usize) {
        let _ = (page_count, page_number);
    }
    fn page_count(&self) -> usize {
        1
    }
    fn page_number(&self) -> usize {
        0
    }
    fn change_page(&self, page_number: isize) {
        let _ = page_number;
    }
    fn current_page(&self) -> SiteRef<'_> {
        SiteRef::new(InertLocation::as_ref(), 0)
    }
    fn prev_page(&self) -> SiteRef<'_> {
        SiteRef::new(InertLocation::as_ref(), 0)
    }
    fn next_page(&self) -> SiteRef<'_> {
        SiteRef::new(InertLocation::as_ref(), 0)
    }
    fn is_changed(&self) -> bool {
        false
    }
    fn set_enabled(&self, enabled: bool) {
        let _ = enabled;
    }
}

/// A component that displays one page among more available pages.
pub trait PageNumComponent: Send + Sync {
    /// Use a page component.
    ///
    /// * `site`: where to put it.
    /// * `style`: the style of page component to use.
    /// * `id`: the ID of the page component.  Pagination controls within the component
    ///   may have IDs that are derived from this.
    /// * `page_count`: initial count of pages.  Must be >= 1.
    /// * `initial_page`: initial page number.  Must be < `page_count`.
    fn at(
        &self,
        site: SiteRef,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageNumControl>;
}

impl PageNumComponent for InertComponent {
    fn at(
        &self,
        site: SiteRef,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageNumControl> {
        let _ = (site, style, id, page_count, initial_page);
        InertControl::arc()
    }
}

//=============================================================================
// The element-based implementation
//=============================================================================

/// Element interface of [`ElementPageNumComponent`].
pub const IFACE_PAGE_NUM: &str = "pagenum";

/// The mutable state of a page node.
struct PageNumState {
    page_count: usize,
    page_number: usize,
    enabled: bool,
}

/// The node of a page element.
#[delegate_trait(ElementNodeImplDelegate)]
struct PageNumNode {
    base: ElementNodeBase,
    id: String,
    state: Mutex<PageNumState>,
}

impl ElementNodeImpl for PageNumNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }

    /// The user changed the page: the element's value is the new page number.
    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(page_number) = value.as_number()
        {
            let mut state = self.state.lock();
            state.page_number = Self::clamp_page(page_number as isize, state.page_count);
        }
        self.base().input_received(name);
    }
}

impl PageNumNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let state = self.state.lock();
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        self.base
            .init_prop(PROP_PAGE_COUNT, number(state.page_count));
        self.base
            .init_prop(PROP_PAGE_NUMBER, number(state.page_number));
        self.base.init_prop(PROP_ENABLED, state.enabled.into());
    }

    /// Clamp a requested page number into the range of `page_count` pages.
    fn clamp_page(page_number: isize, page_count: usize) -> usize {
        page_number
            .max(0)
            .min(page_count.saturating_sub(1) as isize) as usize
    }

    /// Set the page count and number, sending the props that change.  This is a change
    /// made by the application, so it does not mark the control changed.
    fn update_pages(&self, state: &mut PageNumState, page_count: usize, page_number: usize) {
        if state.page_count != page_count {
            self.base.set_prop(PROP_PAGE_COUNT, number(page_count));
            state.page_count = page_count;
        }
        if state.page_number != page_number {
            self.base.set_prop(PROP_PAGE_NUMBER, number(page_number));
            state.page_number = page_number;
        }
    }
}

impl PageNumControl for PageNumNode {
    fn set_pages(&self, page_count: usize, page_number: usize) {
        let mut state = self.state.lock();
        let page_number = Self::clamp_page(page_number as isize, page_count);
        self.update_pages(&mut state, page_count, page_number);
    }

    fn page_count(&self) -> usize {
        self.state.lock().page_count
    }

    fn page_number(&self) -> usize {
        self.state.lock().page_number
    }

    fn change_page(&self, page_number: isize) {
        let mut state = self.state.lock();
        let page_count = state.page_count;
        let page_number = Self::clamp_page(page_number, page_count);
        self.update_pages(&mut state, page_count, page_number);
    }

    fn current_page(&self) -> SiteRef<'_> {
        self.base.slot(SLOT_CURRENT_PAGE)
    }

    fn prev_page(&self) -> SiteRef<'_> {
        self.base.slot(SLOT_PREV_PAGE)
    }

    fn next_page(&self) -> SiteRef<'_> {
        self.base.slot(SLOT_NEXT_PAGE)
    }

    fn is_changed(&self) -> bool {
        self.base.has_event(INPUT_VALUE)
    }

    fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.enabled != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
            state.enabled = enabled;
        }
    }
}

/// The standard [`PageNumComponent`]: a [`pagenum`](IFACE_PAGE_NUM) element with `id`,
/// `pageCount`, `pageNumber`, and `enabled` props; `currentPage`, `prevPage`, and
/// `nextPage` slots.  It reports the page number that the user changes to, zero-based,
/// as its value ([`INPUT_VALUE`]).
pub struct ElementPageNumComponent;

impl PageNumComponent for ElementPageNumComponent {
    fn at(
        &self,
        site: SiteRef,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageNumControl> {
        let Some(node) = site.check(
            |old: &PageNumNode| {
                if old.base.style() == style && old.id == id {
                    // The page count and initial page only apply on creation.  Like
                    // the page number, the count is input state: the only valid way to
                    // change it is `set_pages`, which maps the current page number too.
                    old.base.reset();
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<PageNumNode>| PageNumNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_PAGE_NUM, style, weak.clone()),
                    id: id.to_owned(),
                    state: Mutex::new(PageNumState {
                        page_count,
                        page_number: initial_page,
                        enabled: true,
                    }),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}
