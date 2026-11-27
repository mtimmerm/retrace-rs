//! Tests of the display widgets: the divider, the QR code, the skeleton, and the
//! spinner, rendered to HTML with `dioxus-ssr`.

use retrace_core::{StandardDS, StandardElementDS};
use retrace_dioxus::PROP_CLASS;
use retrace_dioxus_webawesome::{
    DISPLAY_STYLE_DIVIDER_H, DISPLAY_STYLE_DIVIDER_V, DISPLAY_STYLE_QR_CODE,
    DISPLAY_STYLE_SKELETON, DISPLAY_STYLE_SPINNER, DIVIDER_PROP_LABEL_PLACEMENT, DIVIDER_PROP_TEXT,
    QR_CODE_PROP_BACKGROUND, QR_CODE_PROP_ERROR_CORRECTION, QR_CODE_PROP_FILL, QR_CODE_PROP_IMAGE,
    QR_CODE_PROP_IMAGE_BACKGROUND, QR_CODE_PROP_IMAGE_COVERAGE, QR_CODE_PROP_IMAGE_PADDING,
    QR_CODE_PROP_LABEL, QR_CODE_PROP_RADIUS, QR_CODE_PROP_SIZE, QR_CODE_PROP_VALUE,
    SKELETON_PROP_EFFECT,
};

mod common;
use common::render;

#[test]
fn a_dividers_style_is_its_orientation_and_its_text_its_label() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let row = ds.container(site, "row");
        let list = row.content().fragment();
        ds.display(list.next(), DISPLAY_STYLE_DIVIDER_H);
        let labelled = ds.display(list.next(), DISPLAY_STYLE_DIVIDER_V);
        labelled.set_prop(DIVIDER_PROP_TEXT, "or".into());
        labelled.set_prop(DIVIDER_PROP_LABEL_PLACEMENT, "start".into());
    });
    assert!(
        html.contains(
            "<wa-divider orientation=\"horizontal\"></wa-divider>\
             <wa-divider orientation=\"vertical\" label-placement=\"start\">or</wa-divider>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_qr_codes_properties_are_its_attributes() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let code = ds.display(site, DISPLAY_STYLE_QR_CODE);
        code.set_prop(QR_CODE_PROP_VALUE, "https://example.com".into());
        code.set_prop(QR_CODE_PROP_LABEL, "Our site".into());
        code.set_prop(QR_CODE_PROP_SIZE, 200.into());
        code.set_prop(QR_CODE_PROP_FILL, "navy".into());
        code.set_prop(QR_CODE_PROP_BACKGROUND, "white".into());
        code.set_prop(QR_CODE_PROP_RADIUS, 0.5.into());
        code.set_prop(QR_CODE_PROP_ERROR_CORRECTION, "Q".into());
        code.set_prop(QR_CODE_PROP_IMAGE, "/logo.png".into());
        code.set_prop(QR_CODE_PROP_IMAGE_BACKGROUND, "white".into());
        code.set_prop(QR_CODE_PROP_IMAGE_COVERAGE, 0.25.into());
        code.set_prop(QR_CODE_PROP_IMAGE_PADDING, 2.into());
    });
    assert!(
        html.contains(
            "<wa-qr-code value=\"https://example.com\" label=\"Our site\" size=\"200\" \
             fill=\"navy\" background=\"white\" radius=\"0.5\" error-correction=\"Q\" \
             image=\"/logo.png\" image-background=\"white\" image-coverage=\"0.25\" \
             image-padding=\"2\"></wa-qr-code>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_skeleton_and_a_spinner_are_their_components() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let row = ds.container(site, "row");
        let list = row.content().fragment();
        let skeleton = ds.display(list.next(), DISPLAY_STYLE_SKELETON);
        skeleton.set_prop(SKELETON_PROP_EFFECT, "sheen".into());
        let spinner = ds.display(list.next(), DISPLAY_STYLE_SPINNER);
        spinner.set_prop(PROP_CLASS, "big".into());
    });
    assert!(
        html.contains(
            "<wa-skeleton effect=\"sheen\"></wa-skeleton><wa-spinner class=\"big\"></wa-spinner>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}
