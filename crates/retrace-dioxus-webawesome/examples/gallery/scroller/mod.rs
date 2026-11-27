//! Scrollers: `<wa-scroller>`, in the `container` style `scroller`.
//!
//! A row of cards wider than the scroller, which scrolls it.  The demo needs no state:
//! everything it shows comes from its controls.

use std::sync::Arc;

use retrace_core::{DisplayControlExt, EncapsulatedComponent, SiteRef, StandardDS};
use retrace_dioxus::{PROP_CLASS, PROP_GAP};
use retrace_dioxus_webawesome::{
    CARD_SLOT_HEADER, CONTAINER_STYLE_CARD, CONTAINER_STYLE_SCROLLER,
    SCROLLER_PROP_WITHOUT_SCROLLBAR, SCROLLER_PROP_WITHOUT_SHADOW,
};

use crate::common::GalleryDS;

pub struct ScrollerDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl ScrollerDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ScrollerDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A scroller scrolls content that is bigger than it is, with shadows at the \
             edges where there is more to see.",
        );
        let showcase = ds.section(column.next(), "The scroller");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let cards = ds.number_field(row.next(), "cards", "Cards", 1.0, 30.0, 12.0);
        let scrollbar = ds.checkbox_field(row.next(), "scrollbar", "Scrollbar", true);
        let shadow = ds.checkbox_field(row.next(), "shadow", "Shadows", true);

        let scroller = ds.container(showcase.next(), CONTAINER_STYLE_SCROLLER);
        scroller.set_bool(
            SCROLLER_PROP_WITHOUT_SCROLLBAR,
            scrollbar.value() != Some(true),
        );
        scroller.set_bool(SCROLLER_PROP_WITHOUT_SHADOW, shadow.value() != Some(true));
        // A row that doesn't wrap.  Its class, in `gallery.css`, keeps the cards from
        // shrinking to fit the scroller, so that the row is as wide as they are, and
        // leaves room below them for the scrollbar, which some platforms draw over the
        // content.
        let row = ds.container(scroller.content(), "row");
        row.init_number(PROP_GAP, 12.0);
        row.init_str(PROP_CLASS, "gallery-track");
        // The number of cards changes, so they are mapped by key, rather than placed
        // in a fragment: the ones that stay keep their sites ("Identity is the site").
        let items = row.content().mapped();
        for i in 1..=cards.value().round().clamp(1.0, 30.0) as usize {
            let card = ds.container(items.next(&i.to_string()), CONTAINER_STYLE_CARD);
            card.slot(CARD_SLOT_HEADER).text(&format!("Card {i}"));
            card.content().text("Scroll for more");
        }
    }
}
