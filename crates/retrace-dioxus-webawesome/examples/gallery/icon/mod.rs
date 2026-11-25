//! Icons: `<wa-icon>`, in the `icon` style of each icon's name.
//!
//! Every vendored icon, with its name, filtered by what is typed, in the chosen
//! animation.  The demo needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus::{PROP_CLASS, PROP_GAP};
use retrace_dioxus_webawesome::{ICON_PROP_ANIMATION, VENDORED_ICONS};

use crate::common::GalleryDS;

const ANIMATIONS: [&str; 5] = ["none", "beat", "bounce", "shake", "spin"];

pub struct IconDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl IconDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for IconDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "An icon's style is its name.  These come with the crate, from Font Awesome \
             Free; an app registers any others it uses.  An icon is drawn in the text's \
             color.",
        );
        // The controls come first here: the grid is long.
        let props = ds.section(column.next(), "Properties");
        let row = ds.row(props.next(), 16.0);
        let filter = ds.text_field(row.next(), "filter", "Filter", "");
        let animation = ds.choice_field(row.next(), "animation", "Animation", &ANIMATIONS, "none");
        let animation = animation.first_chosen(&ANIMATIONS).unwrap_or("none");

        let showcase = ds.section(column.next(), "The vendored icons");
        let grid = ds.container(showcase.next(), "row");
        grid.init_number(PROP_GAP, 8.0);
        grid.init_str(PROP_CLASS, "gallery-wrap");
        // The icons shown change with the filter, so they are mapped by name, rather
        // than placed in a fragment: an icon that stays keeps its site ("Identity is the
        // site").
        let cells = grid.content().mapped();
        filter.with_value(&mut |filter| {
            let filter = filter.trim().to_lowercase();
            for (name, _) in VENDORED_ICONS
                .iter()
                .filter(|(name, _)| name.contains(&filter))
            {
                let cell = ds.container(cells.next(name), "col");
                cell.init_str(retrace_dioxus::PROP_ALIGN, "center");
                cell.init_number(PROP_GAP, 4.0);
                cell.init_str(PROP_CLASS, "gallery-icon");
                let parts = cell.content().fragment();
                let icon = ds.icon(parts.next(), name);
                if animation == "none" {
                    icon.set_prop(ICON_PROP_ANIMATION, retrace::PropValue::Null);
                } else {
                    icon.set_str(ICON_PROP_ANIMATION, animation);
                }
                parts.next().text(name);
            }
        });
    }
}
