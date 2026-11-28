//! Details, dialogs, and drawers: `<wa-details>`, `<wa-dialog>`, and `<wa-drawer>`, in
//! the `expander` styles `details`, `dialog`, and `drawer`.
//!
//! A details the user expands and collapses, and a dialog and a drawer that buttons
//! open, and buttons in them close.  The expanders hold their own state, so the demo
//! needs none.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};
use retrace_dioxus_webawesome::{
    DETAILS_PROP_APPEARANCE, DRAWER_PROP_PLACEMENT, EXPANDER_STYLE_DETAILS, EXPANDER_STYLE_DIALOG,
    EXPANDER_STYLE_DRAWER,
};

use crate::common::GalleryDS;

const APPEARANCES: [&str; 4] = ["outlined", "filled", "filled-outlined", "plain"];
const PLACEMENTS: [&str; 4] = ["end", "start", "top", "bottom"];

pub struct DetailsDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl DetailsDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for DetailsDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "An expander shows or hides its content: a details is a summary that the \
             user expands and collapses; a dialog and a drawer show their content over \
             the app, while the application expands them.",
        );

        // The details: the user expands and collapses it, and the application can too.
        let section = ds.section(column.next(), "Details");
        let place = section.next();
        let row = ds.row(section.next(), 8.0);
        let expand = ds.sec_button(row.next(), "expand", "Expand").is_clicked();
        let collapse = ds
            .sec_button(row.next(), "collapse", "Collapse")
            .is_clicked();
        let appearance = ds.choice_field(
            section.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "outlined",
        );
        let details = ds.expander(place, EXPANDER_STYLE_DETAILS, "details");
        details.label().text("What is Retrace?");
        ds.text(
            details.content(),
            "An out-of-order, immediate input UI framework: build procedures describe the UI, and the \
             controls keep their own state.",
        );
        details.set_str(
            DETAILS_PROP_APPEARANCE,
            appearance.first_chosen(&APPEARANCES).unwrap_or("outlined"),
        );
        if expand {
            details.set_expanded(true);
        } else if collapse {
            details.set_expanded(false);
        }
        // Asking whether the user changed it is what makes the summary live ("Asking
        // is listening").
        details.is_changed();
        ds.note(
            section.next(),
            if details.is_expanded() {
                "Expanded"
            } else {
                "Collapsed"
            },
        );

        // The dialog and the drawer: only the application opens and closes them, with
        // the buttons below and the buttons in them.
        let section = ds.section(column.next(), "Dialog and drawer");
        let row = ds.row(section.next(), 8.0);
        let open_dialog = ds.sec_button(row.next(), "open-dialog", "Open the dialog");
        let open_drawer = ds.sec_button(row.next(), "open-drawer", "Open the drawer");
        let placement = ds.choice_field(
            section.next(),
            "placement",
            "Drawer placement",
            &PLACEMENTS,
            "end",
        );

        let dialog = ds.expander(section.next(), EXPANDER_STYLE_DIALOG, "dialog");
        if open_dialog.is_clicked() {
            dialog.set_expanded(true);
        }
        // The content is built whether or not the dialog is shown, which keeps it, and
        // its controls' state, while it is hidden.
        let content = ds.column(dialog.content(), 16.0);
        ds.container(content.next(), "h3")
            .content()
            .text("A dialog");
        ds.text(
            content.next(),
            "It can't be closed with Escape, or by clicking outside it: only the \
             application closes it.",
        );
        if ds
            .sec_button(content.next(), "close-dialog", "Close")
            .is_clicked()
        {
            dialog.set_expanded(false);
        }

        let drawer = ds.expander(section.next(), EXPANDER_STYLE_DRAWER, "drawer");
        drawer.set_str(
            DRAWER_PROP_PLACEMENT,
            placement.first_chosen(&PLACEMENTS).unwrap_or("end"),
        );
        if open_drawer.is_clicked() {
            drawer.set_expanded(true);
        }
        let content = ds.column(drawer.content(), 16.0);
        ds.container(content.next(), "h3")
            .content()
            .text("A drawer");
        ds.text(content.next(), "It slides in from the chosen side.");
        if ds
            .sec_button(content.next(), "close-drawer", "Close")
            .is_clicked()
        {
            drawer.set_expanded(false);
        }
    }
}
