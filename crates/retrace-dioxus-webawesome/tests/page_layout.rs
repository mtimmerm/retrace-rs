//! Tests of the page layout, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    CONTAINER_STYLE_PAGE, PAGE_PROP_DISABLE_NAVIGATION_TOGGLE, PAGE_PROP_DISABLE_STICKY,
    PAGE_PROP_MAX_WIDTH, PAGE_PROP_MOBILE_BREAKPOINT, PAGE_PROP_NAVIGATION_PLACEMENT,
    PAGE_SLOT_FOOTER, PAGE_SLOT_HEADER, PAGE_SLOT_NAVIGATION, PAGE_SLOTS,
};

mod common;
use common::render;

#[test]
fn a_page_layout_is_a_wa_page_with_its_slots_filled() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let page = ds.container(site, CONTAINER_STYLE_PAGE);
        page.slot(PAGE_SLOT_HEADER).text("Title");
        page.slot(PAGE_SLOT_NAVIGATION).text("Links");
        page.slot(PAGE_SLOT_FOOTER).text("Fine print");
        page.content().text("Main");
    });
    assert!(
        html.contains(
            "<wa-page class=\"retrace-page\">\
             <div slot=\"header\">Title</div><div slot=\"navigation\">Links</div>\
             <div slot=\"footer\">Fine print</div>Main</wa-page>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_page_layouts_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let page = ds.container(site, CONTAINER_STYLE_PAGE);
        page.set_prop(PROP_CLASS, "app".into());
        page.set_prop(PAGE_PROP_MOBILE_BREAKPOINT, 600.into());
        page.set_prop(PAGE_PROP_NAVIGATION_PLACEMENT, "end".into());
        page.set_prop(PAGE_PROP_DISABLE_STICKY, "banner header".into());
        page.set_prop(PAGE_PROP_DISABLE_NAVIGATION_TOGGLE, true.into());
        // A number is a number of pixels.
        page.set_prop(PAGE_PROP_MAX_WIDTH, 1200.into());
        page.content().text("Main");
    });
    assert!(
        html.contains(
            "<wa-page class=\"retrace-page app\" style=\"max-width: 1200px;\" \
             mobile-breakpoint=\"600\" navigation-placement=\"end\" \
             disable-sticky=\"banner header\" disable-navigation-toggle=\"\">Main</wa-page>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn every_slot_is_a_named_slot_of_wa_page() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let page = ds.container(site, CONTAINER_STYLE_PAGE);
        for name in PAGE_SLOTS {
            page.slot(name).text(name);
        }
    });
    for name in PAGE_SLOTS {
        let filled = format!("<div slot=\"{name}\">{name}</div>");
        assert!(html.contains(&filled), "{filled} in {html}");
    }
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_page_layouts_max_width_can_be_a_css_length() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let page = ds.container(site, CONTAINER_STYLE_PAGE);
        page.set_prop(PAGE_PROP_MAX_WIDTH, "80rem".into());
    });
    assert!(
        html.contains("<wa-page class=\"retrace-page\" style=\"max-width: 80rem;\">"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
