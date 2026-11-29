//! Icons: Bulma's `icon`, drawn with Font Awesome Free's icon font, in the `icon` style
//! of each icon's name.
//!
//! Every mapped icon, with its name, filtered by what is typed, in the chosen size,
//! animation, rotation, and flip.  The demo needs no state: everything it shows comes
//! from its controls.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};
use retrace_dioxus::{PROP_ALIGN, PROP_CLASS, PROP_GAP};

use crate::design_system::{
    AppDS, ICON_NAMES, ICON_PROP_ANIMATION, ICON_PROP_FLIP, ICON_PROP_ROTATE, ICON_PROP_SIZE,
};

/// Bulma's sizes of an icon.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];
/// Font Awesome's animations, and none.
const ANIMATIONS: [&str; 9] = [
    "none",
    "spin",
    "spin-pulse",
    "beat",
    "fade",
    "beat-fade",
    "bounce",
    "flip",
    "shake",
];
/// Font Awesome's rotations, and none.
const ROTATIONS: [&str; 4] = ["none", "90", "180", "270"];
/// Font Awesome's flips, and none.
const FLIPS: [&str; 4] = ["none", "horizontal", "vertical", "both"];

/// The icon demo.
pub struct IconDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl IconDemo {
    /// An icon demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for IconDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "An icon's style is its name.  These are the icons that the icon mapping \
             maps, from Font Awesome Free, whose icon font comes with the app: a fork \
             can map any of its icons.  An icon is drawn in the text's color.",
        );
        // The controls come first here: the grid is long.
        let props = ds.section(column.next(), "Properties");
        let filter = ds.text_field(props.next(), "filter", "Filter", "");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "medium");
        let animation =
            ds.choice_field(props.next(), "animation", "Animation", &ANIMATIONS, "none");
        let row = ds.row(props.next(), 24.0);
        let rotate = ds.choice_field(row.next(), "rotate", "Rotate", &ROTATIONS, "none");
        let flip = ds.choice_field(row.next(), "flip", "Flip", &FLIPS, "none");

        // A choice group always has a choice, but falling back to the default costs
        // nothing.  `none` is no property at all.
        let size = size.first_chosen(&SIZES).unwrap_or("medium");
        let some = |choice: Option<&'static str>| choice.filter(|choice| *choice != "none");
        let animation = some(animation.first_chosen(&ANIMATIONS));
        let rotate = some(rotate.first_chosen(&ROTATIONS));
        let flip = some(flip.first_chosen(&FLIPS));

        let showcase = ds.section(column.next(), "The mapped icons");
        let grid = ds.container(showcase.next(), "row");
        grid.init_number(PROP_GAP, 8.0);
        grid.init_str(PROP_CLASS, "app-wrap");
        // The icons shown change with the filter, so they are mapped by name, rather
        // than placed in a fragment: an icon that stays keeps its site.
        let cells = grid.content().mapped();
        filter.with_value(&mut |filter| {
            let filter = filter.trim().to_lowercase();
            for name in ICON_NAMES.iter().filter(|name| name.contains(&filter)) {
                let cell = ds.container(cells.next(name), "col");
                cell.init_str(PROP_ALIGN, "center");
                cell.init_number(PROP_GAP, 4.0);
                cell.init_str(PROP_CLASS, "app-icon-cell");
                let parts = cell.content().fragment();
                let icon = ds.icon(parts.next(), name);
                icon.set_str(ICON_PROP_SIZE, size);
                // A property that isn't wanted is set to nothing, since a property keeps
                // its value until it is set again.
                for (prop, value) in [
                    (ICON_PROP_ANIMATION, animation),
                    (ICON_PROP_ROTATE, rotate),
                    (ICON_PROP_FLIP, flip),
                ] {
                    match value {
                        Some(value) => icon.set_str(prop, value),
                        None => icon.set_prop(prop, retrace_core::PropValue::Null),
                    }
                }
                parts.next().text(name);
            }
        });
    }
}
