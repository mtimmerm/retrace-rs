//! Heroes: Bulma's `hero`, a full-width banner, in the `hero` container style, and in a
//! style for each of Bulma's colors.
//!
//! A hero, with a title and a subtitle, in the chosen color and size.  The demo needs no
//! state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use super::{COLORS, colored};
use crate::design_system::{
    AppDS, CONTAINER_STYLE_H1, CONTAINER_STYLE_PARA, HERO_PROP_SIZE, HERO_STYLES,
};

/// Bulma's sizes of a hero.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The hero demo.
pub struct HeroDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl HeroDemo {
    /// A hero demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for HeroDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A hero is a full-width banner, usually with a title and a subtitle.  Its \
             style is its color, like hero-primary, or hero, in Bulma's own.",
        );
        let showcase = ds.section(column.next(), "The hero");

        let props = ds.section(column.next(), "Properties");
        let title = ds.text_field(props.next(), "title", "Title", "Retrace");
        let color = ds.choice_field(props.next(), "color", "Color", &COLORS, "primary");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");

        // Choosing another color replaces the hero, since its style is its color.
        let color = color.first_chosen(&COLORS).unwrap_or("primary");
        let hero = ds.container(showcase.next(), colored(&HERO_STYLES, color));
        hero.set_str(
            HERO_PROP_SIZE,
            size.first_chosen(&SIZES).unwrap_or("normal"),
        );
        let body = hero.content().fragment();
        let heading = ds.container(body.next(), CONTAINER_STYLE_H1);
        title.with_value(&mut |text| heading.content().text(text));
        ds.container(body.next(), CONTAINER_STYLE_PARA)
            .content()
            .text("An out-of-order, immediate input UI framework");
    }
}
