//! Columns: Bulma's `columns`, a container group in the `columns` style, whose
//! containers, in the same style, are its columns.
//!
//! A row of the chosen number of columns, each holding a notification, and the first in
//! the chosen size.  The demo needs no state: everything it shows comes from its
//! controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt, SiteRef, StandardDS,
};

use crate::design_system::{
    AppDS, COLUMN_PROP_SIZE, COLUMNS_PROP_CENTERED, COLUMNS_PROP_GAPLESS, COLUMNS_PROP_MOBILE,
    COLUMNS_PROP_MULTILINE, CONTAINER_GROUP_STYLE_COLUMNS, CONTAINER_STYLE_NOTIFICATION_INFO,
    CONTAINER_STYLE_NOTIFICATION_PRIMARY,
};

/// Some of Bulma's sizes of a column, and `equal`, the size that the columns share.
const SIZES: [&str; 6] = ["equal", "narrow", "one-quarter", "one-third", "half", "8"];

/// The columns demo.
pub struct ColumnsDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl ColumnsDemo {
    /// A columns demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ColumnsDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "Columns share a row's width, equally, unless a column has a size of its own. \
             They are a container group: each column is a container added to it.",
        );
        let showcase = ds.section(column.next(), "The columns");

        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let count = ds.number_field(row.next(), "count", "Columns", 1.0, 12.0, 4.0);
        let size = ds.choice_field(row.next(), "size", "First column's size", &SIZES, "equal");
        let row = ds.row(props.next(), 24.0);
        let gapless = ds.checkbox_field(row.next(), "gapless", "Gapless", false);
        let multiline = ds.checkbox_field(row.next(), "multiline", "Multiline", false);
        let centered = ds.checkbox_field(row.next(), "centered", "Centered", false);
        let mobile = ds.checkbox_field(row.next(), "mobile", "Side by side when narrow", false);

        let columns = ds.container_group(showcase.next(), CONTAINER_GROUP_STYLE_COLUMNS);
        columns.set_bool(COLUMNS_PROP_GAPLESS, gapless.value() == Some(true));
        columns.set_bool(COLUMNS_PROP_MULTILINE, multiline.value() == Some(true));
        columns.set_bool(COLUMNS_PROP_CENTERED, centered.value() == Some(true));
        columns.set_bool(COLUMNS_PROP_MOBILE, mobile.value() == Some(true));
        let size = size.first_chosen(&SIZES).unwrap_or("equal");
        // Each column, keyed by its number, holds a notification, so that it can be seen.
        let count = count.value().clamp(1.0, 12.0) as usize;
        for i in 1..=count {
            let column = columns.add(&i.to_string());
            if i == 1 && size != "equal" {
                column.set_str(COLUMN_PROP_SIZE, size);
            } else {
                column.set_prop(COLUMN_PROP_SIZE, PropValue::Null);
            }
            let style = if i == 1 {
                CONTAINER_STYLE_NOTIFICATION_PRIMARY
            } else {
                CONTAINER_STYLE_NOTIFICATION_INFO
            };
            let text = if i == 1 && size != "equal" {
                format!("Column {i}: {size}")
            } else {
                format!("Column {i}")
            };
            ds.container(column.content(), style).content().text(&text);
        }
    }
}
