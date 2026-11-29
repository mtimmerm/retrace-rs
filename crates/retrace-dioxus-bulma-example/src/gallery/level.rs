//! Levels: Bulma's `level`, a row of items with some at each end, in the `level`
//! container style, and its items, in the `level-item` style.
//!
//! A level of statistics, each a heading above a number, centered, and one with items at
//! its ends, like a toolbar.  The demo needs no state: everything it shows comes from
//! its controls.

use std::sync::Arc;

use retrace_core::{DisplayControlExt, EncapsulatedComponent, SiteRef, StandardDS};

use crate::design_system::{
    AppDS, BUTTON_STYLE_DEFAULT_NORMAL, BUTTON_STYLE_PRIMARY_NORMAL, CONTAINER_STYLE_B,
    CONTAINER_STYLE_H3, CONTAINER_STYLE_LEVEL, CONTAINER_STYLE_LEVEL_ITEM, CONTAINER_STYLE_PARA,
    LEVEL_ITEM_PROP_CENTERED, LEVEL_PROP_MOBILE, LEVEL_SLOT_LEFT, LEVEL_SLOT_RIGHT,
};

/// The level demo.
pub struct LevelDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl LevelDemo {
    /// A level demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for LevelDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A level is a row of items, vertically centered: items in its left and right \
             slots are at its ends, and the others are spread out between them.",
        );
        let stats = ds.section(column.next(), "Spread out");
        let toolbar = ds.section(column.next(), "At the ends");
        let props = ds.section(column.next(), "Properties");
        let mobile = ds.checkbox_field(props.next(), "mobile", "A row when narrow", false);
        let mobile = mobile.value() == Some(true);

        // Statistics, spread out, each centered: a heading above a number.
        let level = ds.container(stats.next(), CONTAINER_STYLE_LEVEL);
        level.set_bool(LEVEL_PROP_MOBILE, mobile);
        let items = level.content().fragment();
        for (heading, number) in [
            ("Posts", "3,456"),
            ("Following", "123"),
            ("Followers", "456K"),
        ] {
            let item = ds.container(items.next(), CONTAINER_STYLE_LEVEL_ITEM);
            item.init_bool(LEVEL_ITEM_PROP_CENTERED, true);
            let parts = ds.column(item.content(), 4.0);
            ds.container(parts.next(), CONTAINER_STYLE_PARA)
                .content()
                .text(heading);
            ds.container(parts.next(), CONTAINER_STYLE_H3)
                .content()
                .text(number);
        }

        // A toolbar: a count at the left, and buttons at the right.
        let level = ds.container(toolbar.next(), CONTAINER_STYLE_LEVEL);
        level.set_bool(LEVEL_PROP_MOBILE, mobile);
        let item = ds.container(level.slot(LEVEL_SLOT_LEFT), CONTAINER_STYLE_LEVEL_ITEM);
        let parts = item.content().fragment();
        ds.container(parts.next(), CONTAINER_STYLE_B)
            .content()
            .text("123");
        parts.next().text(" posts");
        let right = level.slot(LEVEL_SLOT_RIGHT).fragment();
        for (i, (style, label)) in [
            (BUTTON_STYLE_DEFAULT_NORMAL, "All"),
            (BUTTON_STYLE_PRIMARY_NORMAL, "New"),
        ]
        .into_iter()
        .enumerate()
        {
            let item = ds.container(right.next(), CONTAINER_STYLE_LEVEL_ITEM);
            let button = ds.button(item.content(), style, &format!("toolbar-{i}"));
            button.label().text(label);
            button.is_clicked();
        }
    }
}
