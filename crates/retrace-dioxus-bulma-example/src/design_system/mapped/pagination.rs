//! Pagination: [Bulma's pagination](https://bulma.io/documentation/components/pagination/).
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

/// The property for the text of a pagination's previous button: "Previous" by default.
pub const PAGINATION_PROP_PREVIOUS_TEXT: &str = "previousText";

/// The property for the text of a pagination's next button: "Next" by default.
pub const PAGINATION_PROP_NEXT_TEXT: &str = "nextText";

/// The property for where a pagination's links are: `left` (the default), between
/// the buttons, `centered`, or `right`.
pub const PAGINATION_PROP_ALIGNMENT: &str = "alignment";

/// The property for a pagination's size: `small`, `normal` (the default), `medium`,
/// or `large`.
pub const PAGINATION_PROP_SIZE: &str = "size";

/// The property for whether a pagination's buttons and links have rounded ends: a Boolean.
pub const PAGINATION_PROP_ROUNDED: &str = "rounded";

/// Renders a page number element as its current page, with Bulma's `pagination` below
/// it: the `pagination` style ([`PAGE_NUM_STYLE_PAGINATION`]).  The pagination has
/// buttons for the previous and next pages, and links to the first and last pages, and
/// the pages either side of the current one, with ellipses for the pages between them.
/// The element's page numbers are zero-based, but the pagination shows them starting
/// with 1.  Its previous and next page slots aren't shown.
///
/// The previous and next buttons' text is the [`PAGINATION_PROP_PREVIOUS_TEXT`] and
/// [`PAGINATION_PROP_NEXT_TEXT`] properties, "Previous" and "Next" by default.  The
/// [`PAGINATION_PROP_ALIGNMENT`], [`PAGINATION_PROP_SIZE`], and
/// [`PAGINATION_PROP_ROUNDED`] properties are Bulma's classes for them, and the
/// [`class`](retrace_dioxus::PROP_CLASS) is the `<div>`'s that holds the page and the
/// pagination.
///
/// Clicking a link, or the previous or next button, reports the page it goes to, when
/// the application listens for it, rather than going anywhere.  The pagination is
/// disabled when its element isn't enabled.
pub fn render_pagination(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    let enabled = element
        .prop(retrace_core::PROP_ENABLED)
        .as_bool()
        .unwrap_or(true);
    let on_click_when = enabled
        && (retrace_dioxus::less_than(
            &retrace_core::PropValue::from(0.0_f64),
            &element.prop(PAGINATION_PROP_PAGE_NUMBER),
        ));
    let on_click_value = retrace_core::PropValue::clone_static(&retrace_dioxus::sum(&[
        element.prop(PAGINATION_PROP_PAGE_NUMBER),
        retrace_core::PropValue::from(-1.0_f64),
    ]));
    let on_click_2_when = enabled
        && (retrace_dioxus::less_than(
            &retrace_dioxus::sum(&[
                element.prop(PAGINATION_PROP_PAGE_NUMBER),
                retrace_core::PropValue::from(1.0_f64),
            ]),
            &element.prop(PAGINATION_PROP_PAGE_COUNT),
        ));
    let on_click_2_value = retrace_core::PropValue::clone_static(&retrace_dioxus::sum(&[
        element.prop(PAGINATION_PROP_PAGE_NUMBER),
        retrace_core::PropValue::from(1.0_f64),
    ]));
    let on_click_3_when = enabled;
    let on_click_3_value =
        retrace_core::PropValue::clone_static(&retrace_core::PropValue::from(0.0_f64));
    let on_click_4_when = enabled;
    let on_click_4_value = retrace_core::PropValue::clone_static(&retrace_dioxus::sum(&[
        element.prop(PAGINATION_PROP_PAGE_NUMBER),
        retrace_core::PropValue::from(-1.0_f64),
    ]));
    let on_click_5_when = enabled;
    let on_click_5_value = retrace_core::PropValue::clone_static(&retrace_dioxus::sum(&[
        element.prop(PAGINATION_PROP_PAGE_NUMBER),
        retrace_core::PropValue::from(1.0_f64),
    ]));
    let on_click_6_when = enabled;
    let on_click_6_value = retrace_core::PropValue::clone_static(&retrace_dioxus::sum(&[
        element.prop(PAGINATION_PROP_PAGE_COUNT),
        retrace_core::PropValue::from(-1.0_f64),
    ]));
    let on_click = element.clone();
    let on_click_2 = element.clone();
    let on_click_3 = element.clone();
    let on_click_4 = element.clone();
    let on_click_5 = element.clone();
    let on_click_6 = element.clone();
    rsx! {
        div {
            "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("retrace-pagination"), element.prop(retrace_dioxus::PROP_CLASS)])),
            {element.slot(retrace_core::SLOT_CURRENT_PAGE).render()}
            nav {
                "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("pagination"), match retrace_dioxus::text_of(&element.prop(PAGINATION_PROP_ALIGNMENT)).as_deref() { Some("centered") => retrace_core::PropValue::from("is-centered"), Some("right") => retrace_core::PropValue::from("is-right"), _ => retrace_core::PropValue::Null }, match retrace_dioxus::text_of(&element.prop(PAGINATION_PROP_SIZE)).as_deref() { Some("small") => retrace_core::PropValue::from("is-small"), Some("medium") => retrace_core::PropValue::from("is-medium"), Some("large") => retrace_core::PropValue::from("is-large"), _ => retrace_core::PropValue::Null }, if retrace_dioxus::truthy(&element.prop(PAGINATION_PROP_ROUNDED)) { retrace_core::PropValue::from("is-rounded") } else { retrace_core::PropValue::Null }])),
                "role": "navigation",
                "aria-label": "pagination",
                "data-retrace-id": "{element.id()}",
                a {
                    "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("pagination-previous"), if !(retrace_dioxus::less_than(&retrace_core::PropValue::from(0.0_f64), &element.prop(PAGINATION_PROP_PAGE_NUMBER))) { retrace_core::PropValue::from("is-disabled") } else { retrace_core::PropValue::Null }])),
                    "role": "button",
                    "href": retrace_dioxus::attribute(if enabled && (retrace_dioxus::less_than(&retrace_core::PropValue::from(0.0_f64), &element.prop(PAGINATION_PROP_PAGE_NUMBER))) { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                    "aria-disabled": retrace_dioxus::attribute(if !(enabled && (retrace_dioxus::less_than(&retrace_core::PropValue::from(0.0_f64), &element.prop(PAGINATION_PROP_PAGE_NUMBER)))) { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                    onclick: move |event: MouseEvent| {
                        event.prevent_default();
                        let value = on_click_value.clone();
                        on_click.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
                        if on_click_when && on_click.listens_for(retrace_core::INPUT_VALUE) {
                            event.stop_propagation();
                            on_click.send_value(retrace_core::INPUT_VALUE, &value);
                        }
                    },
                    {retrace_dioxus::text_of(&retrace_dioxus::first_truthy([element.prop(PAGINATION_PROP_PREVIOUS_TEXT), retrace_core::PropValue::from("Previous")])).unwrap_or_default()}
                }
                a {
                    "class": retrace_dioxus::attribute(retrace_dioxus::join_words(&[retrace_core::PropValue::from("pagination-next"), if !(retrace_dioxus::less_than(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)]), &element.prop(PAGINATION_PROP_PAGE_COUNT))) { retrace_core::PropValue::from("is-disabled") } else { retrace_core::PropValue::Null }])),
                    "role": "button",
                    "href": retrace_dioxus::attribute(if enabled && (retrace_dioxus::less_than(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)]), &element.prop(PAGINATION_PROP_PAGE_COUNT))) { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                    "aria-disabled": retrace_dioxus::attribute(if !(enabled && (retrace_dioxus::less_than(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)]), &element.prop(PAGINATION_PROP_PAGE_COUNT)))) { retrace_core::PropValue::from("true") } else { retrace_core::PropValue::Null }),
                    onclick: move |event: MouseEvent| {
                        event.prevent_default();
                        let value = on_click_2_value.clone();
                        on_click_2.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
                        if on_click_2_when && on_click_2.listens_for(retrace_core::INPUT_VALUE) {
                            event.stop_propagation();
                            on_click_2.send_value(retrace_core::INPUT_VALUE, &value);
                        }
                    },
                    {retrace_dioxus::text_of(&retrace_dioxus::first_truthy([element.prop(PAGINATION_PROP_NEXT_TEXT), retrace_core::PropValue::from("Next")])).unwrap_or_default()}
                }
                ul {
                    "class": "pagination-list",
                    if retrace_dioxus::less_than(&retrace_core::PropValue::from(0.0_f64), &element.prop(PAGINATION_PROP_PAGE_NUMBER)) {
                        li {
                            a {
                                "class": "pagination-link",
                                "role": "button",
                                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                                "aria-label": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("Go to page "), retrace_core::PropValue::from(1.0_f64)])),
                                onclick: move |event: MouseEvent| {
                                    event.prevent_default();
                                    let value = on_click_3_value.clone();
                                    on_click_3.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
                                    if on_click_3_when && on_click_3.listens_for(retrace_core::INPUT_VALUE) {
                                        event.stop_propagation();
                                        on_click_3.send_value(retrace_core::INPUT_VALUE, &value);
                                    }
                                },
                                {retrace_dioxus::text_of(&retrace_core::PropValue::from(1.0_f64)).unwrap_or_default()}
                            }
                        }
                    }
                    if retrace_dioxus::less_than(&retrace_core::PropValue::from(2.0_f64), &element.prop(PAGINATION_PROP_PAGE_NUMBER)) {
                        li {
                            span {
                                "class": "pagination-ellipsis",
                                {retrace_dioxus::text_of(&retrace_core::PropValue::from("…")).unwrap_or_default()}
                            }
                        }
                    }
                    if retrace_dioxus::less_than(&retrace_core::PropValue::from(1.0_f64), &element.prop(PAGINATION_PROP_PAGE_NUMBER)) {
                        li {
                            a {
                                "class": "pagination-link",
                                "role": "button",
                                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                                "aria-label": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("Go to page "), element.prop(PAGINATION_PROP_PAGE_NUMBER)])),
                                onclick: move |event: MouseEvent| {
                                    event.prevent_default();
                                    let value = on_click_4_value.clone();
                                    on_click_4.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
                                    if on_click_4_when && on_click_4.listens_for(retrace_core::INPUT_VALUE) {
                                        event.stop_propagation();
                                        on_click_4.send_value(retrace_core::INPUT_VALUE, &value);
                                    }
                                },
                                {retrace_dioxus::text_of(&element.prop(PAGINATION_PROP_PAGE_NUMBER)).unwrap_or_default()}
                            }
                        }
                    }
                    li {
                        a {
                            "class": "pagination-link is-current",
                            "aria-current": "page",
                            "aria-label": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("Page "), retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)])])),
                            {retrace_dioxus::text_of(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)])).unwrap_or_default()}
                        }
                    }
                    if retrace_dioxus::less_than(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(2.0_f64)]), &element.prop(PAGINATION_PROP_PAGE_COUNT)) {
                        li {
                            a {
                                "class": "pagination-link",
                                "role": "button",
                                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                                "aria-label": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("Go to page "), retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(2.0_f64)])])),
                                onclick: move |event: MouseEvent| {
                                    event.prevent_default();
                                    let value = on_click_5_value.clone();
                                    on_click_5.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
                                    if on_click_5_when && on_click_5.listens_for(retrace_core::INPUT_VALUE) {
                                        event.stop_propagation();
                                        on_click_5.send_value(retrace_core::INPUT_VALUE, &value);
                                    }
                                },
                                {retrace_dioxus::text_of(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(2.0_f64)])).unwrap_or_default()}
                            }
                        }
                    }
                    if retrace_dioxus::less_than(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(3.0_f64)]), &element.prop(PAGINATION_PROP_PAGE_COUNT)) {
                        li {
                            span {
                                "class": "pagination-ellipsis",
                                {retrace_dioxus::text_of(&retrace_core::PropValue::from("…")).unwrap_or_default()}
                            }
                        }
                    }
                    if retrace_dioxus::less_than(&retrace_dioxus::sum(&[element.prop(PAGINATION_PROP_PAGE_NUMBER), retrace_core::PropValue::from(1.0_f64)]), &element.prop(PAGINATION_PROP_PAGE_COUNT)) {
                        li {
                            a {
                                "class": "pagination-link",
                                "role": "button",
                                "href": retrace_dioxus::attribute(if enabled { retrace_core::PropValue::from("#") } else { retrace_core::PropValue::Null }),
                                "aria-label": retrace_dioxus::attribute(retrace_dioxus::concat(&[retrace_core::PropValue::from("Go to page "), element.prop(PAGINATION_PROP_PAGE_COUNT)])),
                                onclick: move |event: MouseEvent| {
                                    event.prevent_default();
                                    let value = on_click_6_value.clone();
                                    on_click_6.set_user_prop(PAGINATION_PROP_PAGE_NUMBER, &value);
                                    if on_click_6_when && on_click_6.listens_for(retrace_core::INPUT_VALUE) {
                                        event.stop_propagation();
                                        on_click_6.send_value(retrace_core::INPUT_VALUE, &value);
                                    }
                                },
                                {retrace_dioxus::text_of(&element.prop(PAGINATION_PROP_PAGE_COUNT)).unwrap_or_default()}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Register the widget for each style in [`PAGINATION_STYLES`], with `registration`, and install
/// what it is made of: `bulma/components/pagination.scss`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::design_system::install_asset(registration, "bulma/components/pagination.scss");
    for style in PAGINATION_STYLES {
        registration.register(
            retrace_core::IFACE_PAGE_NUM,
            style,
            Arc::new(render_pagination),
        );
    }
}
