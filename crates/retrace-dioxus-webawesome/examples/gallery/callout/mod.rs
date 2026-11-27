//! Callouts: `<wa-callout>`, in a `container` style for each of its variants in each of
//! its sizes, like `callout-warning-m`.
//!
//! A callout of each variant, in the chosen size and appearance, with the same message,
//! and an icon for each.  The demo needs no state: everything it shows comes from its
//! controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};
use retrace_dioxus_webawesome::{
    CALLOUT_PROP_APPEARANCE, CALLOUT_SIZES, CALLOUT_SLOT_ICON, CALLOUT_STYLES, CALLOUT_VARIANTS,
};

use crate::common::GalleryDS;

const APPEARANCES: [&str; 5] = ["filled-outlined", "filled", "outlined", "plain", "accent"];

/// The icon of each variant's callout, in the order of [`CALLOUT_VARIANTS`].
const ICONS: [&str; 5] = [
    "circle-info",
    "star",
    "circle-check",
    "triangle-exclamation",
    "circle-exclamation",
];

pub struct CalloutDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl CalloutDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for CalloutDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A callout is an important message, like a tip, a warning, or an error, shown \
             with the content around it.  Its style is callout, then its variant and size, \
             like callout-warning-m.",
        );
        let showcase = ds.section(column.next(), "Variants");

        let props = ds.section(column.next(), "Properties");
        let message = ds.text_field(
            props.next(),
            "message",
            "Message",
            "Changes are saved as you type.",
        );
        let size = ds.choice_field(props.next(), "size", "Size", &CALLOUT_SIZES, "m");
        let appearance = ds.choice_field(
            props.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "filled-outlined",
        );
        let icons = ds.checkbox_field(props.next(), "icons", "Icons", true);

        let size = size.first_chosen(&CALLOUT_SIZES).unwrap_or("m");
        let size = CALLOUT_SIZES.iter().position(|s| *s == size).unwrap_or(2);
        let appearance = appearance
            .first_chosen(&APPEARANCES)
            .unwrap_or("filled-outlined");

        for (i, icon) in ICONS.iter().enumerate() {
            // The style of each variant in the chosen size, from the widget's list of its
            // styles.  Choosing another size replaces the callouts ("Identity is the
            // site").
            let callout = ds.container(
                showcase.next(),
                CALLOUT_STYLES[i * CALLOUT_SIZES.len() + size],
            );
            callout.set_str(CALLOUT_PROP_APPEARANCE, appearance);
            // A slot keeps its content, so an unwanted icon is blanked ("Slots keep their
            // content").
            if icons.value() == Some(true) {
                ds.icon(callout.slot(CALLOUT_SLOT_ICON), icon);
            } else {
                callout.slot(CALLOUT_SLOT_ICON).blank();
            }
            message.with_value(&mut |text| {
                callout
                    .content()
                    .text(&format!("{}: {text}", CALLOUT_VARIANTS[i]))
            });
        }
    }
}
