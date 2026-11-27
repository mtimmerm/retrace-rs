//! Tests of the card, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    CARD_PROP_APPEARANCE, CARD_PROP_ORIENTATION, CARD_SLOT_FOOTER, CARD_SLOT_HEADER, CARD_SLOTS,
    CONTAINER_STYLE_CARD,
};

mod common;
use common::render;

#[test]
fn a_card_is_a_wa_card_with_its_slots_filled() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let card = ds.container(site, CONTAINER_STYLE_CARD);
        card.slot(CARD_SLOT_HEADER).text("Title");
        card.slot(CARD_SLOT_FOOTER).text("More");
        card.content().text("Body");
    });
    assert!(
        html.contains(
            "<wa-card><div slot=\"header\">Title</div><div slot=\"footer\">More</div>Body</wa-card>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_cards_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let card = ds.container(site, CONTAINER_STYLE_CARD);
        card.set_prop(PROP_CLASS, "profile".into());
        card.set_prop(CARD_PROP_APPEARANCE, "filled".into());
        card.set_prop(CARD_PROP_ORIENTATION, "horizontal".into());
        card.content().text("Body");
    });
    assert!(
        html.contains(
            "<wa-card class=\"profile\" appearance=\"filled\" orientation=\"horizontal\">Body\
             </wa-card>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn every_slot_is_a_named_slot_of_wa_card() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let card = ds.container(site, CONTAINER_STYLE_CARD);
        for name in CARD_SLOTS {
            card.slot(name).text(name);
        }
    });
    for name in CARD_SLOTS {
        let filled = format!("<div slot=\"{name}\">{name}</div>");
        assert!(html.contains(&filled), "{filled} in {html}");
    }
    assert!(errors.is_empty(), "{errors:?}");
}
