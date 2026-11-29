//! Tags: Bulma's `tag`, a small colored label, in the `tag` container style, and in a
//! style for each of Bulma's colors.
//!
//! A tag of each color, in the chosen size, rounded and light or not.  The demo needs no
//! state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use super::COLORS;
use crate::design_system::{AppDS, TAG_PROP_LIGHT, TAG_PROP_ROUNDED, TAG_PROP_SIZE, TAG_STYLES};

/// Bulma's sizes of a tag.
const SIZES: [&str; 3] = ["normal", "medium", "large"];

/// The tag demo.
pub struct TagDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl TagDemo {
    /// A tag demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for TagDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A tag is a small colored label, like a status or a category.  Its style is \
             its color, like tag-primary, or tag, in Bulma's own.",
        );
        let showcase = ds.section(column.next(), "Colors");

        let props = ds.section(column.next(), "Properties");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");
        let row = ds.row(props.next(), 24.0);
        let rounded = ds.checkbox_field(row.next(), "rounded", "Rounded", false);
        let light = ds.checkbox_field(row.next(), "light", "Light", false);
        let size = size.first_chosen(&SIZES).unwrap_or("normal");

        // A tag of each color: the styles are the plain one, then one for each color.
        let row = ds.row(showcase.next(), 8.0);
        for (color, style) in COLORS.iter().zip(TAG_STYLES) {
            let tag = ds.container(row.next(), style);
            tag.set_str(TAG_PROP_SIZE, size);
            tag.set_bool(TAG_PROP_ROUNDED, rounded.value() == Some(true));
            tag.set_bool(TAG_PROP_LIGHT, light.value() == Some(true));
            tag.content().text(color);
        }
    }
}
