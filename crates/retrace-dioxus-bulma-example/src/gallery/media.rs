//! Media objects: Bulma's `media`, content beside media, in the `media` container style.
//!
//! A comment: its author's picture at its left, its text, and a delete button at its
//! right, which removes it, until it is shown again.  Whether it is shown is the check
//! box's state, so the demo needs none.

use std::sync::Arc;

use retrace_core::{DisplayControlExt, EncapsulatedComponent, SiteRef, StandardDS};

use crate::design_system::{
    AppDS, BUTTON_STYLE_DELETE, CONTAINER_STYLE_B, CONTAINER_STYLE_MEDIA, CONTAINER_STYLE_PARA,
    CONTAINER_STYLE_SMALL, ICON_PROP_SIZE, ICON_STYLE_CIRCLE_USER, MEDIA_SLOT_LEFT,
    MEDIA_SLOT_RIGHT,
};

/// The media object demo.
pub struct MediaDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl MediaDemo {
    /// A media object demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for MediaDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A media object is content beside media, like a comment beside its author's \
             picture: its left and right slots are at its sides, and its content takes the \
             space between them.",
        );
        let showcase = ds.section(column.next(), "A comment");
        let props = ds.section(column.next(), "Properties");
        let shown = ds.checkbox_field(props.next(), "shown", "Shown", true);

        if shown.value() != Some(true) {
            ds.note(showcase.next(), "The comment was deleted.");
            return;
        }
        let media = ds.container(showcase.next(), CONTAINER_STYLE_MEDIA);
        let picture = ds.icon(media.slot(MEDIA_SLOT_LEFT), ICON_STYLE_CIRCLE_USER);
        picture.init_str(ICON_PROP_SIZE, "large");
        let para = ds.container(media.content(), CONTAINER_STYLE_PARA);
        let parts = para.content().fragment();
        ds.container(parts.next(), CONTAINER_STYLE_B)
            .content()
            .text("Ada Lovelace");
        parts.next().text(" ");
        ds.container(parts.next(), CONTAINER_STYLE_SMALL)
            .content()
            .text("@ada · 31 minutes ago");
        parts.next().text(
            " — The engine might compose elaborate and scientific pieces of music of any \
             degree of complexity or extent.",
        );
        // Deleting it unchecks the check box, which holds whether it is shown.
        let delete = ds.button(media.slot(MEDIA_SLOT_RIGHT), BUTTON_STYLE_DELETE, "delete");
        delete.label().text("Delete the comment");
        if delete.is_clicked() {
            shown.set_value(Some(false));
            // The comment was built from the check box's old value: ask for another build,
            // which reads the new one.
            site.context().refresh_listener().fire();
        }
    }
}
