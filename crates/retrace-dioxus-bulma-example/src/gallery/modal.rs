//! Modals: Bulma's `modal`, an expander in the `modal` style, shown in front of
//! everything while it is expanded, which only the application opens and closes.
//!
//! A button that opens a modal, a box with a message and a button that closes it.  The
//! modal holds whether it is open, so the demo needs no state.

use std::sync::Arc;

use retrace_core::{EncapsulatedComponent, SiteRef, StandardDS};

use crate::design_system::{
    AppDS, BUTTON_STYLE_PRIMARY_NORMAL, CONTAINER_STYLE_BOX, CONTAINER_STYLE_H4,
    CONTAINER_STYLE_PARA, EXPANDER_STYLE_MODAL,
};

/// The modal demo.
pub struct ModalDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl ModalDemo {
    /// A modal demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ModalDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A modal is an expander that is shown in front of everything else while it is \
             expanded.  Only the application opens and closes it: its label isn't shown, \
             and the user can't close it.",
        );
        let showcase = ds.section(column.next(), "The modal");
        let open = ds.button(showcase.next(), BUTTON_STYLE_PRIMARY_NORMAL, "open");
        open.label().text("Open the modal");

        let modal = ds.expander(showcase.next(), EXPANDER_STYLE_MODAL, "modal");
        if open.is_clicked() {
            modal.set_expanded(true);
        }
        // Its content: a box, with a message, and a button that closes the modal.
        let the_box = ds.container(modal.content(), CONTAINER_STYLE_BOX);
        let parts = ds.column(the_box.content(), 16.0);
        ds.container(parts.next(), CONTAINER_STYLE_H4)
            .content()
            .text("A modal");
        ds.container(parts.next(), CONTAINER_STYLE_PARA)
            .content()
            .text(
                "Everything behind it is hidden until it is closed.  Only the application \
             closes it: here, when the button is clicked.",
            );
        let close = ds.button(parts.next(), BUTTON_STYLE_PRIMARY_NORMAL, "close");
        close.label().text("Close");
        if close.is_clicked() {
            modal.set_expanded(false);
        }
        ds.note(
            showcase.next(),
            if modal.is_expanded() {
                "The modal is open."
            } else {
                "The modal is closed."
            },
        );
    }
}
