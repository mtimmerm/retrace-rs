//! QR codes: [`<wa-qr-code>`](https://webawesome.com/docs/components/qr-code).
//!
//! Generated from the widget mapping `qr_code.yml`: edit the mapping, and generate this
//! file again, rather than editing it.

use std::sync::Arc;

use dioxus::prelude::*;

/// The `display` style `qr-code`.
pub const DISPLAY_STYLE_QR_CODE: &str = "qr-code";

/// Every style that the widget is registered for.
pub const QR_CODE_STYLES: [&str; 1] = [DISPLAY_STYLE_QR_CODE];

/// The property for the text that a QR code encodes, like a URL.
pub const QR_CODE_PROP_VALUE: &str = retrace_core::PROP_VALUE;

/// The property for a description of a QR code for assistive technologies.  Its
/// value is used unless this is set.
pub const QR_CODE_PROP_LABEL: &str = "label";

/// The property for the size of a QR code, in pixels: 128 by default.
pub const QR_CODE_PROP_SIZE: &str = "size";

/// The property for the color of a QR code's squares: any CSS color, but not a CSS
/// custom property.
pub const QR_CODE_PROP_FILL: &str = "fill";

/// The property for the color behind a QR code's squares: any CSS color, or
/// `transparent`, but not a CSS custom property.
pub const QR_CODE_PROP_BACKGROUND: &str = "background";

/// The property for how rounded the corners of a QR code's squares are: from 0 (the
/// default, square) to 0.5.
pub const QR_CODE_PROP_RADIUS: &str = "radius";

/// The property for a QR code's level of error correction, which lets it be read
/// when it is partly hidden or damaged: `L`, `M`, `Q`, or `H` (the default, the most).
pub const QR_CODE_PROP_ERROR_CORRECTION: &str = "errorCorrection";

/// The property for the URL of an image to draw in the middle of a QR code, like a logo.
pub const QR_CODE_PROP_IMAGE: &str = "image";

/// The property for the color drawn behind a QR code's image: its background color
/// unless this is set.
pub const QR_CODE_PROP_IMAGE_BACKGROUND: &str = "imageBackground";

/// The property for the largest part of a QR code's size that its image covers: 0.5
/// by default.  The image hides squares, which error correction makes up for.
pub const QR_CODE_PROP_IMAGE_COVERAGE: &str = "imageCoverage";

/// The property for the padding around a QR code's image.  Web Awesome 3.15 doesn't
/// use it.
pub const QR_CODE_PROP_IMAGE_PADDING: &str = "imagePadding";

/// Renders a QR code as a `<wa-qr-code>`: a URL or other short text, its
/// [`QR_CODE_PROP_VALUE`], encoded as an image that a phone can scan.
///
/// Its [`QR_CODE_PROP_VALUE`], [`QR_CODE_PROP_LABEL`], [`QR_CODE_PROP_SIZE`],
/// [`QR_CODE_PROP_FILL`], [`QR_CODE_PROP_BACKGROUND`], [`QR_CODE_PROP_RADIUS`],
/// [`QR_CODE_PROP_ERROR_CORRECTION`], [`QR_CODE_PROP_IMAGE`],
/// [`QR_CODE_PROP_IMAGE_BACKGROUND`], [`QR_CODE_PROP_IMAGE_COVERAGE`], and
/// [`QR_CODE_PROP_IMAGE_PADDING`] properties are passed on when they are set, and its
/// [`class`](retrace_dioxus::PROP_CLASS) is the `wa-qr-code`'s.
pub fn render_qr_code(
    _iface: &str,
    _style: &str,
    element: ReadSignal<retrace_dioxus::ElementRef>,
) -> Element {
    let element = element();
    rsx! {
        wa-qr-code {
            "class": retrace_dioxus::attribute(element.prop(retrace_dioxus::PROP_CLASS)),
            "value": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_VALUE)),
            "label": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_LABEL)),
            "size": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_SIZE)),
            "fill": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_FILL)),
            "background": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_BACKGROUND)),
            "radius": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_RADIUS)),
            "error-correction": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_ERROR_CORRECTION)),
            "image": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_IMAGE)),
            "image-background": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_IMAGE_BACKGROUND)),
            "image-coverage": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_IMAGE_COVERAGE)),
            "image-padding": retrace_dioxus::attribute(element.prop(QR_CODE_PROP_IMAGE_PADDING)),
        }
    }
}

/// Register the widget for each style in [`QR_CODE_STYLES`], with `registration`, and install
/// what it is made of: `qr-code`.
pub(crate) fn register(registration: &mut dyn retrace_dioxus::DioxusAppRegistration) {
    crate::assets::install_component(registration, "qr-code");
    for style in QR_CODE_STYLES {
        registration.register(retrace_core::IFACE_DISPLAY, style, Arc::new(render_qr_code));
    }
}
