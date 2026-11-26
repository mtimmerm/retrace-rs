//! Cards: `<wa-card>`, in the `container` style `card`.
//!
//! A card with content in the slots that are switched on, in the chosen appearance and
//! orientation.  The demo needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    BUTTON_STYLE_BRAND_S, CARD_PROP_APPEARANCE, CARD_PROP_ORIENTATION, CARD_SLOT_FOOTER,
    CARD_SLOT_HEADER, CARD_SLOT_MEDIA, CONTAINER_STYLE_CARD,
};

use crate::common::GalleryDS;

const APPEARANCES: [&str; 5] = ["outlined", "filled", "filled-outlined", "plain", "accent"];
const ORIENTATIONS: [&str; 2] = ["vertical", "horizontal"];

pub struct CardDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl CardDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for CardDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A card groups related content and actions in a bordered container, with \
             slots for media, a header, and a footer around its content.",
        );
        // The card isn't in a section: a card in a card would be hard to tell apart.
        // Its place is reserved, with a container, and it is built after the controls
        // ("Build order isn't render order").
        let place = ds.column(column.next(), 0.0);

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let appearance = ds.choice_field(
            row.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "outlined",
        );
        let orientation = ds.choice_field(
            row.next(),
            "orientation",
            "Orientation",
            &ORIENTATIONS,
            "vertical",
        );
        let row = ds.row(props.next(), 24.0);
        let media = ds.checkbox_field(row.next(), "media", "Media", true);
        let header = ds.checkbox_field(row.next(), "header", "Header", true);
        let footer = ds.checkbox_field(row.next(), "footer", "Footer", true);

        let card = ds.container(place.next(), CONTAINER_STYLE_CARD);
        card.set_str(
            CARD_PROP_APPEARANCE,
            appearance.first_chosen(&APPEARANCES).unwrap_or("outlined"),
        );
        card.set_str(
            CARD_PROP_ORIENTATION,
            orientation
                .first_chosen(&ORIENTATIONS)
                .unwrap_or("vertical"),
        );
        // A slot that is switched off is blanked: it keeps its content otherwise
        // ("Slots keep their content"), and the card leaves out an empty one.
        if media.value() == Some(true) {
            let image = ds.container(card.slot(CARD_SLOT_MEDIA), "div");
            image.init_str(
                retrace_dioxus::PROP_STYLE,
                "height: 8rem; background: linear-gradient(135deg, \
                 var(--wa-color-brand-fill-loud), var(--wa-color-success-fill-loud))",
            );
        } else {
            card.slot(CARD_SLOT_MEDIA).blank();
        }
        if header.value() == Some(true) {
            ds.container(card.slot(CARD_SLOT_HEADER), "b")
                .content()
                .text("Mountain cabin");
        } else {
            card.slot(CARD_SLOT_HEADER).blank();
        }
        if footer.value() == Some(true) {
            let book = ds.button(card.slot(CARD_SLOT_FOOTER), BUTTON_STYLE_BRAND_S, "book");
            book.label().text("Book now");
            book.is_clicked();
        } else {
            card.slot(CARD_SLOT_FOOTER).blank();
        }
        ds.text(
            card.content(),
            "A quiet retreat with a view of the lake, two bedrooms, and a wood stove.",
        );
    }
}
