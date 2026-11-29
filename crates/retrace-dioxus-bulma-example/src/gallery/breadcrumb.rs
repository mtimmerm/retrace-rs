//! Breadcrumbs: Bulma's `breadcrumb`, a button group in the `breadcrumb` style, whose
//! buttons, in the same style, are its levels.
//!
//! The trail of the levels of a path, the last of which is where the user is: clicking
//! a level goes back up to it.  The path is the text field's state, which the levels
//! set, so the demo needs none.  A level that is clicked sets it after the trail was
//! built from it, so it asks for another build.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, PropValue, SelectionControlExt, SiteRef, StandardDS,
};

use crate::design_system::{
    AppDS, BREADCRUMB_ITEM_PROP_ACTIVE, BREADCRUMB_PROP_ALIGNMENT, BREADCRUMB_PROP_SEPARATOR,
    BREADCRUMB_PROP_SIZE, BUTTON_GROUP_STYLE_BREADCRUMB, ICON_STYLE_HOUSE,
};

/// The path the trail starts at.
const PATH: &str = "Home/Documents/Reports/2026";
/// Bulma's separators of a breadcrumb's levels, and `slash`, its own.
const SEPARATORS: [&str; 5] = ["slash", "arrow", "bullet", "dot", "succeeds"];
/// Where a breadcrumb can be.
const ALIGNMENTS: [&str; 3] = ["left", "centered", "right"];
/// Bulma's sizes of a breadcrumb.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The breadcrumb demo.
pub struct BreadcrumbDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl BreadcrumbDemo {
    /// A breadcrumb demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for BreadcrumbDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A breadcrumb is the trail of levels down to where the user is: a button \
             group, each of whose buttons is a level, a link.  Click a level to go back up \
             to it, or type a path.",
        );
        let showcase = ds.section(column.next(), "The breadcrumb");

        let props = ds.section(column.next(), "Properties");
        let path = ds.text_field(props.next(), "path", "Path", PATH);
        let separator =
            ds.choice_field(props.next(), "separator", "Separator", &SEPARATORS, "slash");
        let alignment =
            ds.choice_field(props.next(), "alignment", "Alignment", &ALIGNMENTS, "left");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");
        let reset = ds.sec_button(props.next(), "reset", "Set the path back");
        if reset.is_clicked() {
            path.set_value(PATH.to_owned());
        }

        let trail = ds.button_group(showcase.next(), BUTTON_GROUP_STYLE_BREADCRUMB, "trail");
        trail.label().text("Where you are");
        match separator.first_chosen(&SEPARATORS).unwrap_or("slash") {
            "slash" => trail.set_prop(BREADCRUMB_PROP_SEPARATOR, PropValue::Null),
            separator => trail.set_str(BREADCRUMB_PROP_SEPARATOR, separator),
        }
        trail.set_str(
            BREADCRUMB_PROP_ALIGNMENT,
            alignment.first_chosen(&ALIGNMENTS).unwrap_or("left"),
        );
        trail.set_str(
            BREADCRUMB_PROP_SIZE,
            size.first_chosen(&SIZES).unwrap_or("normal"),
        );

        // A level for each part of the path, keyed by its place in it; the last is where
        // the user is.  Clicking a level sets the path to the levels down to it.
        let mut levels = Vec::new();
        path.with_value(&mut |path| {
            levels = path
                .split('/')
                .filter(|level| !level.is_empty())
                .map(str::to_owned)
                .collect();
        });
        for (i, level) in levels.iter().enumerate() {
            let item = trail.add(&i.to_string());
            if i == 0 {
                ds.icon(item.icon(), ICON_STYLE_HOUSE);
            } else {
                item.icon().blank();
            }
            item.label().text(level);
            item.set_bool(BREADCRUMB_ITEM_PROP_ACTIVE, i + 1 == levels.len());
            if item.is_clicked() {
                path.set_value(levels[..=i].join("/"));
                // The trail was built from the old path: ask for another build, which
                // builds it from the new one.
                site.context().refresh_listener().fire();
            }
        }
    }
}
