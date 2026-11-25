//! QR codes: `<wa-qr-code>`, in the `display` style `qr-code`.
//!
//! A QR code of the text that is typed, in the chosen size and roundness.  The demo
//! needs no state: everything it shows comes from its controls.

use std::sync::Arc;

use retrace::{ChildPosition, DisplayControlExt, EncapsulatedComponent, StandardDS};
use retrace_dioxus_webawesome::{
    DISPLAY_STYLE_QR_CODE, QR_CODE_PROP_RADIUS, QR_CODE_PROP_SIZE, QR_CODE_PROP_VALUE,
};

use crate::common::GalleryDS;

pub struct QrCodeDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl QrCodeDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for QrCodeDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A QR code encodes text, like a URL, as an image that a phone can scan.",
        );
        let showcase = ds.section(column.next(), "The QR code");

        let props = ds.section(column.next(), "Properties");
        let value = ds.text_field(props.next(), "value", "Value", "https://webawesome.com");
        let row = ds.row(props.next(), 16.0);
        let size = ds.number_field(row.next(), "size", "Size", 64.0, 320.0, 160.0);
        let radius = ds.number_field(row.next(), "radius", "Radius", 0.0, 0.5, 0.0);

        let code = ds.display(showcase.next(), DISPLAY_STYLE_QR_CODE);
        value.with_value(&mut |value| code.set_str(QR_CODE_PROP_VALUE, value));
        code.set_number(QR_CODE_PROP_SIZE, size.value());
        code.set_number(QR_CODE_PROP_RADIUS, radius.value());
    }
}
