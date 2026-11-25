//! Tests of the inputs, rendered to HTML with `dioxus-ssr`.

use retrace::{DisplayControlExt, StandardDS, StandardElementDS};
use retrace_dioxus_webawesome::{
    BOOLEAN_INPUT_STYLE_CHECKBOX, BOOLEAN_INPUT_STYLE_SWITCH, INPUT_PROP_APPEARANCE,
    INPUT_PROP_PILL, INPUT_PROP_SIZE, NUMBER_INPUT_STYLE_SLIDER, NUMBER_INPUT_STYLE_SPINNER,
    SELECTION_GROUP_STYLE_SEGMENTED, STRING_INPUT_STYLE_MULTILINE, STRING_INPUT_STYLE_PASSWORD,
};

mod common;
use common::render;

#[test]
fn a_string_input_is_a_native_input_of_its_type_in_a_field() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let input = ds.string_input(site, STRING_INPUT_STYLE_PASSWORD, "secret", true, "abc");
        input.label().text("Password");
        input.placeholder().text("Your password");
        input.description().text("The password you signed up with");
        input.help().text("At least 8 characters");
        input.error().text("Too short");
        input.set_str(INPUT_PROP_APPEARANCE, "filled");
        input.set_bool(INPUT_PROP_PILL, true);
        input.set_str(INPUT_PROP_SIZE, "s");
        input.is_changed();
    });
    // The label is above the input, and the help and error are its hint, below it.  An
    // error makes the field invalid.
    assert!(
        html.contains(
            "<div class=\"retrace-field wa-size-s wa-invalid\">\
             <label for=\"retrace-1\">Password</label>\
             <input id=\"retrace-1\" data-retrace-id=\"1\" type=\"password\" \
             class=\"wa-filled wa-pill\" value=\"abc\" placeholder=\"Your password\" \
             title=\"The password you signed up with\" required=true aria-invalid=\"true\" \
             aria-describedby=\"retrace-1-hint\"/>\
             <div id=\"retrace-1-hint\" class=\"retrace-hint\">At least 8 characters\
             <span class=\"retrace-error\">Too short</span></div></div>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_multiline_string_input_is_a_wa_textarea() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let input = ds.string_input(site, STRING_INPUT_STYLE_MULTILINE, "notes", false, "");
        input.set_enabled(false);
        input.is_changed();
    });
    assert!(
        html.contains(
            "<wa-textarea data-retrace-id=\"1\" value=\"\" disabled=true>\
             </wa-textarea>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn boolean_inputs_are_wa_checkboxes_and_switches() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = ds.container(site, "col").content().fragment();
        let check = ds.boolean_input(
            list.next(),
            BOOLEAN_INPUT_STYLE_CHECKBOX,
            "a",
            false,
            Some(true),
        );
        check.label().text("Check");
        check.is_changed();
        let switch = ds.boolean_input(
            list.next(),
            BOOLEAN_INPUT_STYLE_SWITCH,
            "b",
            false,
            Some(false),
        );
        switch.label().text("Switch");
        switch.is_changed();
    });
    // The label is the default slot.
    assert!(
        html.contains(
            "<wa-checkbox data-retrace-id=\"2\" checked=true>\
             Check</wa-checkbox>"
        ),
        "{html}"
    );
    assert!(
        html.contains(
            "<wa-switch data-retrace-id=\"3\">\
             Switch</wa-switch>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn number_inputs_are_wa_number_inputs_and_sliders() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = ds.container(site, "col").content().fragment();
        let spinner = ds.number_input(
            list.next(),
            NUMBER_INPUT_STYLE_SPINNER,
            "a",
            false,
            0.0,
            10.0,
            2.5,
        );
        spinner.is_changed();
        let slider = ds.number_input(
            list.next(),
            NUMBER_INPUT_STYLE_SLIDER,
            "b",
            false,
            0.0,
            100.0,
            50.0,
        );
        slider.is_changed();
    });
    assert!(
        html.contains("<wa-number-input data-retrace-id=\"2\" value=\"2.5\" min=\"0\" max=\"10\">"),
        "{html}"
    );
    assert!(
        html.contains("<wa-slider data-retrace-id=\"3\" value=\"50\" min=\"0\" max=\"100\">"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_selection_group_is_a_wa_radio_group_of_wa_radios() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let group = ds.selection(site, SELECTION_GROUP_STYLE_SEGMENTED, "color", false);
        group.label().text("Color");
        for value in ["red", "green"] {
            let option = group.add_option(value, value == "green");
            option.label().text(value);
            option.is_changed();
        }
    });
    // Each radio's value is its ID, and the selected one is marked for the script,
    // which makes it the group's value.
    assert!(
        html.contains(
            "<wa-radio-group><span slot=\"label\">Color</span>\
             <wa-radio data-retrace-id=\"2\" appearance=\"button\" value=\"color-red\" \
             data-retrace-checked=false>\
             red</wa-radio>\
             <wa-radio data-retrace-id=\"3\" appearance=\"button\" value=\"color-green\" \
             data-retrace-checked=true>\
             green</wa-radio></wa-radio-group>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_slot_shown_as_an_attribute_is_its_text_without_its_elements() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let input = ds.string_input(site, STRING_INPUT_STYLE_PASSWORD, "p", false, "");
        let parts = input.placeholder().fragment();
        parts.next().text("Pick ");
        ds.container(parts.next(), "b").content().text("bold");
        parts.next().text("a password");
        input.is_changed();
    });
    assert!(html.contains("placeholder=\"Pick a password\""), "{html}");
    assert!(errors.is_empty(), "{errors:?}");
}
