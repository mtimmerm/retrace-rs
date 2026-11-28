//! Pagination: [`<wa-pagination>`](https://webawesome.com/docs/components/pagination)s.
//!
//! Generated from the widget mapping `pagination.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `pagenum` style `pagination`.
pub const PAGE_NUM_STYLE_PAGINATION: &str = "pagination";

/// Every style that the widget is registered for.
pub const PAGINATION_STYLES: [&str; 1] = [PAGE_NUM_STYLE_PAGINATION];

/// The property `pageCount` of a `pagenum` widget.
pub const PAGINATION_PROP_PAGE_COUNT: &str = retrace_core::PROP_PAGE_COUNT;

/// The property `pageNumber` of a `pagenum` widget.
pub const PAGINATION_PROP_PAGE_NUMBER: &str = retrace_core::PROP_PAGE_NUMBER;

/// The property for a pagination's format: `standard` (the default), with a button
/// for each page that it shows, or `compact`, with only the previous and next
/// buttons, and the page number between them.
pub const PAGINATION_PROP_FORMAT: &str = "format";

/// The property for a pagination's appearance: one of Web Awesome's, `outlined`
/// (the default), `filled`, or `plain`.
pub const PAGINATION_PROP_APPEARANCE: &str = "appearance";

/// The property for how many pages a pagination shows buttons for on each side of
/// the current page: 2 by default.
pub const PAGINATION_PROP_SIBLING_COUNT: &str = "siblingCount";

/// The property for how many pages a pagination always shows buttons for at the
/// start and end: 1 by default.
pub const PAGINATION_PROP_BOUNDARY_COUNT: &str = "boundaryCount";

/// The property for whether a pagination has buttons for the first and last pages,
/// too: a Boolean.
pub const PAGINATION_PROP_WITH_EDGES: &str = "withEdges";

/// The property for whether a pagination is without its buttons for the previous
/// and next pages: a Boolean.
pub const PAGINATION_PROP_WITHOUT_NAV: &str = "withoutNav";

/// The property for whether a pagination is hidden when there is only one page: a
/// Boolean.
pub const PAGINATION_PROP_HIDE_SINGLE_PAGE: &str = "hideSinglePage";

/// The property for a pagination's label, which assistive technologies read:
/// "Pagination", translated, by default.
pub const PAGINATION_PROP_LABEL: &str = "label";

/// Renders a page number element as its current page, with a
/// [`<wa-pagination>`](https://webawesome.com/docs/components/pagination) below it: the
/// `pagination` style ([`PAGE_NUM_STYLE_PAGINATION`]).  The pagination has a button for
/// each of the element's pages, or for some of them, with ellipses for the rest, and
/// buttons for the previous and next pages.  The element's page numbers are zero-based,
/// but the pagination shows them starting with 1.
///
/// The element's previous and next page slots aren't shown.  The
/// [`PAGINATION_PROP_FORMAT`], [`PAGINATION_PROP_APPEARANCE`],
/// [`PAGINATION_PROP_SIBLING_COUNT`], [`PAGINATION_PROP_BOUNDARY_COUNT`],
/// [`PAGINATION_PROP_WITH_EDGES`], [`PAGINATION_PROP_WITHOUT_NAV`],
/// [`PAGINATION_PROP_HIDE_SINGLE_PAGE`], and [`PAGINATION_PROP_LABEL`] properties are
/// passed on to the pagination when they are set, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s that holds the page and the
/// pagination.
///
/// The pagination shows the element's page number, and reports the user's changes to
/// it, when the application listens for them: `<wa-pagination>` reports them with an
/// event that Dioxus can't listen for, so the crate's script reports them through the
/// presenter's [DOM event channel](retrace_dioxus::dom_events).  The pagination is
/// disabled when its element isn't enabled.
pub fn render_pagination(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    element.on_dom_event("page", |element, value| {
        let number = value
            .as_number()
            .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));
        let Some(number) = number else {
            return;
        };
        let value = retrace_core::PropValue::from(number);
        element.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
        if element.listens_for(retrace_core::INPUT_VALUE) {
            element.send_value(retrace_core::INPUT_VALUE, &value);
        }
    });
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-pagination"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_CURRENT_PAGE).render()}
            wa-pagination {
                "data-retrace-id": "{element.id()}",
                "total": retrace_dioxus::attribute(element.prop(PAGINATION_PROP_PAGE_COUNT)),
                "page-size": retrace_dioxus::attribute(retrace_core::PropValue::from(1.0_f64)),
                "page": retrace_dioxus::attribute(retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)])),
                "format": retrace_dioxus::attribute(element.prop(PAGINATION_PROP_FORMAT)),
                "appearance": retrace_dioxus::attribute(element.prop(PAGINATION_PROP_APPEARANCE)),
                "sibling-count": retrace_dioxus::attribute(element.prop(PAGINATION_PROP_SIBLING_COUNT)),
                "boundary-count": retrace_dioxus::attribute(element.prop(PAGINATION_PROP_BOUNDARY_COUNT)),
                "with-edges": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(PAGINATION_PROP_WITH_EDGES)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
                "without-nav": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(PAGINATION_PROP_WITHOUT_NAV)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
                "hide-single-page": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(PAGINATION_PROP_HIDE_SINGLE_PAGE)) { retrace_core::PropValue::from("") } else { retrace_core::PropValue::Null }),
                "label": retrace_dioxus::attribute(element.prop(PAGINATION_PROP_LABEL)),
                "disabled": !enabled,
            }
        }
    }
}

/// Register the widget for each style in [`PAGINATION_STYLES`], with `registration`, and install
/// what it is made of: `pagination`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "pagination");
    for style in PAGINATION_STYLES {
        registration.register(
            retrace_core::IFACE_PAGE_NUM,
            style,
            Arc::new(render_pagination),
        );
    }
}
