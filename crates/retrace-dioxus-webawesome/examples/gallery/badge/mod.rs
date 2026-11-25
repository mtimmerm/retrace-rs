//! Badges: `<wa-badge>`, in a `container` style for each of its variants in each of its
//! sizes, like `badge-brand-m`.
//!
//! A badge of each variant, in the chosen size, with the same content, and one on a
//! button.  The demo needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    BADGE_PROP_APPEARANCE, BADGE_PROP_ATTENTION, BADGE_PROP_PILL, BADGE_SIZES, BADGE_STYLES,
    BADGE_VARIANTS, BUTTON_STYLE_NEUTRAL_M, CONTAINER_STYLE_BADGE_DANGER_S,
};

use crate::common::GalleryDS;

const APPEARANCES: [&str; 4] = ["accent", "filled", "outlined", "filled-outlined"];
const ATTENTIONS: [&str; 3] = ["none", "pulse", "bounce"];

pub struct BadgeDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl BadgeDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for BadgeDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A badge is a status, a count, or a label that draws attention to what is \
             beside it.  Its style is badge, then its variant and size, like badge-brand-m.",
        );
        let showcase = ds.section(column.next(), "Variants");

        let props = ds.section(column.next(), "Properties");
        let text = ds.text_field(props.next(), "text", "Text", "New");
        let size = ds.choice_field(props.next(), "size", "Size", &BADGE_SIZES, "m");
        let row = ds.row(props.next(), 16.0);
        let appearance = ds.choice_field(
            row.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "accent",
        );
        let attention = ds.choice_field(row.next(), "attention", "Attention", &ATTENTIONS, "none");
        let pill = ds.checkbox_field(props.next(), "pill", "Pill", false);

        let size = size.first_chosen(&BADGE_SIZES).unwrap_or("m");
        let size = BADGE_SIZES.iter().position(|s| *s == size).unwrap_or(2);
        let appearance = appearance.first_chosen(&APPEARANCES).unwrap_or("accent");
        let attention = attention.first_chosen(&ATTENTIONS).unwrap_or("none");

        let row = ds.row(showcase.next(), 8.0);
        for i in 0..BADGE_VARIANTS.len() {
            // The style of each variant in the chosen size, from the widget's list of
            // its styles.
            let badge = ds.container(row.next(), BADGE_STYLES[i * BADGE_SIZES.len() + size]);
            text.with_value(&mut |text| badge.content().text(text));
            badge.set_str(BADGE_PROP_APPEARANCE, appearance);
            badge.set_str(BADGE_PROP_ATTENTION, attention);
            badge.set_bool(BADGE_PROP_PILL, pill.value() == Some(true));
        }

        // A badge is often a count on a button: the button's badge slot holds it.
        let inbox = ds.button(showcase.next(), BUTTON_STYLE_NEUTRAL_M, "inbox");
        inbox.label().text("Inbox");
        let count = ds.container(inbox.badge(), CONTAINER_STYLE_BADGE_DANGER_S);
        count.init_bool(BADGE_PROP_PILL, true);
        count.content().text("12");
        inbox.is_clicked();
    }
}
