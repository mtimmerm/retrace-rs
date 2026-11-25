//! Generating a widget's code from its mapping: a YAML description of how an element
//! interface is rendered as an HTML element, usually a web component.
//!
//! See [`generate_widget`].

use std::error::Error;
use std::fmt::{self, Write};

use indexmap::IndexMap;
use serde::Deserialize;

//=============================================================================
// The mapping
//=============================================================================

/// A widget mapping: how the elements of one interface are rendered as an HTML element,
/// usually a web component, read from YAML by [`generate_widget`].
///
/// Names in a mapping are resolved like this:
///
/// - An attribute's value is a property (one of the [`props`](Self::props)' keys), a
///   style dimension (one of the [`style_dimensions`](Self::style_dimensions)' keys),
///   `enabled` or `disabled` (see [`enable_prop`](Self::enable_prop)), or else a
///   literal value.  A literal can include a style dimension's value as its key in
///   braces, as in `font-size: var(--wa-font-size-{SIZES})`.
/// - A slot (in a [`SlotNode`], a [`TagNode::when_slot`], or a
///   [`TagNode::slot_attributes`]' value) is one of the
///   [`slots`](Self::slots)' keys, or else the name of a slot, such as `label`, which is
///   one of Retrace's standard slots (`retrace::SLOT_LABEL`) if it has that name.
/// - An event's name ([`EventMapping::send_event`]) is one of Retrace's standard
///   inputs, such as `c` (`retrace::INPUT_CLICK`), or a custom one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WidgetMapping {
    /// The element interface that the widget renders, as in `button`.
    pub iface: String,
    /// The documentation of the widget's module: what it renders, briefly, as in
    /// "Buttons: [`<wa-button>`](...)."
    pub module_doc: String,
    /// The documentation of the widget's renderer.
    pub doc: String,
    /// What the widget is made of, installed when it is registered: each is passed to
    /// the install function given to [`generate_widget`], like the name of a web
    /// component whose module must be installed.
    #[serde(default)]
    pub install: Vec<String>,
    /// The styles that the widget is registered for, besides those of the
    /// [`style_dimensions`](Self::style_dimensions).
    #[serde(default)]
    pub styles: Vec<String>,
    /// The dimensions of the styles that the widget is registered for, in order, each
    /// with its values: the widget is registered for each combination of values, joined
    /// by `-`, as in `brand-m`.  The keys name the dimensions, as in `VARIANTS`.
    #[serde(default)]
    pub style_dimensions: IndexMap<String, DimensionValues>,
    /// What the styles of the [`style_dimensions`](Self::style_dimensions) start with,
    /// before the first dimension's value, as in `badge` for `badge-brand-m`: for an
    /// interface whose other styles they would be confused with, such as a container's.
    pub style_prefix: Option<String>,
    /// The prefix of the names of the constants that the code defines, as in `BUTTON`.
    pub prefix: String,
    /// Whether the widget takes the input focus when the application asks it to: its
    /// root HTML element is the one that takes it.
    #[serde(default)]
    pub focusable: bool,
    /// The properties that the widget passes on, by the name of their constants, without
    /// the prefix, as in `PROP_APPEARANCE`.  A property named `class` is the element's
    /// `class` (`PROP_CLASS`), which has no constant of its own.  The constant of one
    /// named for one of Retrace's standard properties, like `expanded`, is that
    /// property's (`retrace::PROP_EXPANDED`).
    #[serde(default)]
    pub props: IndexMap<String, PropMapping>,
    /// The Boolean property that enables the widget (unless it is `false`), as in
    /// `enabled`: with [`enable_listeners`](Self::enable_listeners), what an `enabled`
    /// or `disabled` value means.
    pub enable_prop: Option<String>,
    /// The events that the widget is only enabled while the application listens for, as
    /// in `c`.
    #[serde(default)]
    pub enable_listeners: Vec<String>,
    /// The widget's slots, by the name of their constants, without the prefix, as in
    /// `SLOT_HEADER`.
    #[serde(default)]
    pub slots: IndexMap<String, SlotMapping>,
    /// The DOM events that the widget's root HTML element reports through the
    /// presenter's [DOM event channel](crate::dom_events), by the name they are
    /// reported with, as in `value`: a widget library's script reports them.  The root
    /// HTML element has the element's ID, as the channel requires.
    #[serde(default)]
    pub reports: IndexMap<String, ReportMapping>,
    /// The HTML element that the widget renders.
    pub root: TagNode,
}

/// The values of a style dimension: see [`WidgetMapping::style_dimensions`].
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum DimensionValues {
    /// The values, which are their attributes' values too.
    List(Vec<String>),
    /// The values, each with the attribute value it stands for, as in `h: horizontal`.
    Map(IndexMap<String, String>),
}

impl DimensionValues {
    /// The values, as they are in styles.
    fn values(&self) -> Vec<&str> {
        match self {
            Self::List(values) => values.iter().map(String::as_str).collect(),
            Self::Map(values) => values.keys().map(String::as_str).collect(),
        }
    }
}

/// A property that a widget passes on: see [`WidgetMapping::props`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropMapping {
    /// The property's name, as in `mobileBreakpoint`.
    pub name: String,
    /// The type of the property's value.
    #[serde(default, rename = "type")]
    pub kind: PropType,
    /// The documentation of the property's constant.
    pub doc: Option<String>,
}

/// The type of a property's value, which decides how it is passed on to an attribute.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PropType {
    /// A string, passed on as it is.
    #[default]
    String,
    /// A number, or a string: passed on as a number in its shortest form, or as it is.
    Number,
    /// A Boolean, passed on as a boolean attribute: present when it is `true`.
    Bool,
    /// A Boolean, passed on as `true` or `false`: for one of HTML's own boolean
    /// attributes, like `required`, which Dioxus sets or removes for a Boolean (and
    /// removes for an empty value), or an attribute that Dioxus sets as the HTML
    /// element's property, like `checked`, which is its current state.
    BoolProperty,
}

/// A slot of a widget: see [`WidgetMapping::slots`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotMapping {
    /// The slot's name, as in `header`, or `""` for the main slot.
    pub name: String,
    /// The documentation of the slot's constant, following "Slot: ".
    pub doc: Option<String>,
}

/// What a widget renders: an HTML element, or the content of a slot.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Node {
    /// An HTML element.
    Tag(Box<TagNode>),
    /// The content of a slot.
    Slot(SlotNode),
    /// A property's text.
    Text(TextNode),
}

/// A property's value as text, rendered in place: nothing if the property isn't set.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextNode {
    /// The property, one of the [`props`](WidgetMapping::props)' keys.
    pub text: String,
}

/// An HTML element that a widget renders.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagNode {
    /// The element's tag, as in `wa-button`.
    pub tag: String,
    /// A slot that must have content for the element to be rendered at all.
    pub when_slot: Option<String>,
    /// The element's `slot` attribute: the slot of its parent web component that it is
    /// in.
    pub slot: Option<String>,
    /// The element's attributes whose values are the text of a slot, by name, with the
    /// slot (see [`WidgetMapping`]): the slot's runs of text, concatenated, leaving out
    /// its elements, or no attribute if there is no text.  For a web component that
    /// takes as an attribute what the element has as a slot, like a placeholder.
    #[serde(default)]
    pub slot_attributes: IndexMap<String, String>,
    /// The element's attributes, by name, with their values: see [`WidgetMapping`].
    #[serde(default)]
    pub attributes: IndexMap<String, String>,
    /// The events that the element reports, by the name of the HTML event, as in
    /// `click`.
    #[serde(default)]
    pub events: IndexMap<String, EventMapping>,
    /// The element's content.
    #[serde(default)]
    pub content: Vec<Node>,
}

/// The content of a slot, rendered in place.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotNode {
    /// The slot: see [`WidgetMapping`].
    pub slot: String,
}

/// An HTML event that a widget reports to the application, when the application listens
/// for it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventMapping {
    /// When the event is reported: `enabled` or `disabled` (see
    /// [`WidgetMapping::enable_prop`]).  Always, if it isn't set.
    pub when: Option<String>,
    /// Whether the event stops propagating when it is reported.
    #[serde(default)]
    pub stop: bool,
    /// The input event that is sent to the application, as in `c`.
    pub send_event: String,
}

/// A DOM event that a widget's element reports through the presenter's
/// [DOM event channel](crate::dom_events), with a value: see [`WidgetMapping::reports`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportMapping {
    /// What the reported value is.  A report whose value isn't one is ignored.
    pub value: ReportValue,
    /// The input event that is sent to the application, as in `+`: with
    /// [`send_unchecked`](Self::send_unchecked), only when the value is `true`.
    pub send_event: Option<String>,
    /// For a Boolean value: the input event that is sent instead of
    /// [`send_event`](Self::send_event) when it is `false`, as in `-` for an expander
    /// whose `+` is sent when it is `true`.
    pub send_unchecked: Option<String>,
    /// The input value that is sent to the application with the reported value, as in
    /// `=` (`retrace::INPUT_VALUE`).
    pub send_value: Option<String>,
    /// The property, one of the [`props`](WidgetMapping::props)' keys, that is the
    /// value, as the user changed it.  The report records it (see
    /// `ElementRef::set_user_prop`), whether or not the application listens for it.
    pub set_prop: Option<String>,
}

/// What a reported value is: see [`ReportMapping::value`].
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ReportValue {
    /// A Boolean.
    Bool,
    /// A string.
    Text,
    /// A number, or a string of one.
    Number,
}

/// A widget mapping that can't be read, or describes something that can't be generated.
#[derive(Debug)]
pub struct MappingError(String);

impl fmt::Display for MappingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for MappingError {}

//=============================================================================
// Generation
//=============================================================================

/// Generate the code of a widget from its mapping, `yaml` (see [`WidgetMapping`]): the
/// source of the module `module` of a widget library, which defines constants for the
/// widget's styles, properties, and slots, the widget's renderer, `render_<module>`, and
/// `register`, which registers the renderer for each of the widget's styles.
///
/// `install_fn` is the path of the widget library's function that installs what a
/// widget is made of, as in `crate::assets::install_component`: `register` calls it
/// with the registration and each of the mapping's [`install`](WidgetMapping::install)
/// names.
///
/// The code uses `dioxus::prelude`, `retrace`, and `retrace_dioxus`.  It is laid out as
/// `rustfmt` would, except that `rustfmt` leaves the content of the `rsx!` macro alone.
pub fn generate_widget(yaml: &str, module: &str, install_fn: &str) -> Result<String, MappingError> {
    check_module_name(module)?;
    let mapping: WidgetMapping = serde_yaml::from_str(yaml)
        .map_err(|error| MappingError(format!("reading the mapping {module}: {error}")))?;
    Generator {
        mapping: &mapping,
        module,
        out: String::new(),
        handlers: Vec::new(),
    }
    .generate(install_fn)
}

/// Generate the module that contains the modules of generated widgets, `modules` (see
/// [`generate_widget`]): it declares them, re-exports everything in them, and defines
/// `register`, which registers all of them, in order.  A widget library declares it as
/// a private module, and re-exports everything in it, so that the widgets' constants and
/// renderers are its own, and calls its `register` from its own registration function.
pub fn generate_widgets_module(modules: &[&str]) -> Result<String, MappingError> {
    for module in modules {
        check_module_name(module)?;
    }
    let mut out = String::from(
        "//! The widgets generated from their mappings: each module is generated from the \
         widget\n//! mapping of the same name.\n//!\n//! Generated with the widgets' modules: \
         generate it again, with them, rather than\n//! editing it.\n\n",
    );
    for module in modules {
        let _ = writeln!(out, "mod {module};");
    }
    out.push('\n');
    for module in modules {
        let _ = writeln!(out, "pub use {module}::*;");
    }
    out.push_str(
        "\n/// Register every generated widget with `registration`, for all of its styles, and \
         install\n/// what each is made of.\npub(crate) fn register(registration: &mut dyn \
         retrace_dioxus::DioxusAppRegistration) {\n",
    );
    for module in modules {
        let _ = writeln!(out, "    {module}::register(registration);");
    }
    out.push_str("}\n");
    Ok(out)
}

/// Fail unless `module` can be a module's name: a Rust identifier in snake case.
fn check_module_name(module: &str) -> Result<(), MappingError> {
    let valid = module
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && module
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if valid {
        Ok(())
    } else {
        Err(MappingError(format!(
            "`{module}` can't be a module's name: it must be a Rust identifier in snake case"
        )))
    }
}

/// Retrace's standard element interfaces, by name, with their constants.
const IFACES: &[(&str, &str)] = &[
    ("icon", "IFACE_ICON"),
    ("display", "IFACE_DISPLAY"),
    ("stringFormatter", "IFACE_STRING_FORMATTER"),
    ("numberFormatter", "IFACE_NUMBER_FORMATTER"),
    ("window", "IFACE_WINDOW"),
    ("container", "IFACE_CONTAINER"),
    ("image", "IFACE_IMAGE"),
    ("list", "IFACE_LIST"),
    ("page", "IFACE_PAGE"),
    ("expander", "IFACE_EXPANDER"),
    ("button", "IFACE_BUTTON"),
    ("booleanInput", "IFACE_BOOLEAN_INPUT"),
    ("numberInput", "IFACE_NUMBER_INPUT"),
    ("stringInput", "IFACE_STRING_INPUT"),
    ("selection+", "IFACE_SELECTION_GROUP"),
    ("selection", "IFACE_SELECTION"),
    ("container+", "IFACE_CONTAINER_GROUP"),
    ("expander+", "IFACE_EXPANDER_GROUP"),
    ("button+", "IFACE_BUTTON_GROUP"),
];

/// Retrace's standard slots, by name, with their constants.
const SLOTS: &[(&str, &str)] = &[
    ("", "SLOT_MAIN"),
    ("title", "SLOT_TITLE"),
    ("description", "SLOT_DESCRIPTION"),
    ("alt", "SLOT_ALT"),
    ("currentPage", "SLOT_CURRENT_PAGE"),
    ("prevPage", "SLOT_PREV_PAGE"),
    ("nextPage", "SLOT_NEXT_PAGE"),
    ("label", "SLOT_LABEL"),
    ("badge", "SLOT_BADGE"),
    ("icon", "SLOT_ICON"),
    ("help", "SLOT_HELP"),
    ("error", "SLOT_ERROR"),
    ("placeholder", "SLOT_PLACEHOLDER"),
];

/// Retrace's standard properties, by name, with their constants.
const PROPS: &[(&str, &str)] = &[
    ("id", "PROP_ID"),
    ("value", "PROP_VALUE"),
    ("src", "PROP_SRC"),
    ("enabled", "PROP_ENABLED"),
    ("required", "PROP_REQUIRED"),
    ("minValue", "PROP_MIN_VALUE"),
    ("maxValue", "PROP_MAX_VALUE"),
    ("pageCount", "PROP_PAGE_COUNT"),
    ("pageNumber", "PROP_PAGE_NUMBER"),
    ("expanded", "PROP_EXPANDED"),
    ("title", "PROP_TITLE"),
];

/// Retrace's standard inputs, by name, with their constants.
const INPUTS: &[(&str, &str)] = &[
    ("!", "INPUT_PONG"),
    ("c", "INPUT_CLICK"),
    ("d", "INPUT_DOUBLE_CLICK"),
    ("f+", "INPUT_FOCUS"),
    ("f-", "INPUT_BLUR"),
    ("&", "INPUT_CONTEXT_MENU"),
    ("x", "INPUT_REMOVE"),
    ("+", "INPUT_EXPAND"),
    ("-", "INPUT_COLLAPSE"),
    ("<<", "INPUT_MOVE_LEFT"),
    (">>", "INPUT_MOVE_RIGHT"),
    ("=", "INPUT_VALUE"),
];

/// The Dioxus event types of the HTML events that a widget can report.
const EVENTS: &[(&str, &str)] = &[
    ("click", "MouseEvent"),
    ("dblclick", "MouseEvent"),
    ("contextmenu", "MouseEvent"),
    ("mousedown", "MouseEvent"),
    ("mouseup", "MouseEvent"),
    ("focus", "FocusEvent"),
    ("blur", "FocusEvent"),
    ("keydown", "KeyboardEvent"),
    ("keyup", "KeyboardEvent"),
    ("input", "FormEvent"),
    ("change", "FormEvent"),
];

/// The expression of the standard constant for `name` in `table`, or of `name` itself.
fn standard(table: &[(&str, &str)], name: &str) -> String {
    match table.iter().find(|(n, _)| *n == name) {
        Some((_, constant)) => format!("retrace::{constant}"),
        None => format!("{name:?}"),
    }
}

/// `name` in constant case: `booleanInput` is `BOOLEAN_INPUT`, `neutral-xs` is
/// `NEUTRAL_XS`.
fn constant_case(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
        out.push(match c {
            '-' | ' ' | '.' => '_',
            c => c.to_ascii_uppercase(),
        });
    }
    out
}

/// The ordinal of `index`, counting from zero: "first", "second", ...
fn ordinal(index: usize) -> String {
    const ORDINALS: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
    ORDINALS
        .get(index)
        .map_or_else(|| format!("{}th", index + 1), |o| (*o).to_owned())
}

/// What an attribute's value is.
enum Value<'a> {
    /// A property, with its constant's expression and type.
    Prop(String, PropType),
    /// The element's classes.
    Class,
    /// The value of a style dimension, in the local variable with this name.
    Dimension(String),
    /// Whether the widget is enabled (`true`) or disabled (`false`).
    Enabled(bool),
    /// A literal.
    Literal(&'a str),
}

/// The state of generating a widget's code.
struct Generator<'a> {
    mapping: &'a WidgetMapping,
    module: &'a str,
    out: String,
    /// The local variable of each event handler's clone of the element, in the order
    /// they are rendered.
    handlers: Vec<String>,
}

impl<'a> Generator<'a> {
    /// Generate the module.
    fn generate(mut self, install_fn: &str) -> Result<String, MappingError> {
        let m = self.mapping;
        if m.styles.is_empty() && m.style_dimensions.is_empty() {
            return Err(self.error("has no styles or style dimensions"));
        }
        self.header();
        self.styles();
        self.props();
        self.slots();
        self.renderer()?;
        self.register(install_fn);
        Ok(self.out)
    }

    fn error(&self, what: &str) -> MappingError {
        MappingError(format!("the mapping {} {what}", self.module))
    }

    /// Append `text` as a doc comment with `marker` (`///` or `//!`), indented by
    /// `indent`.
    fn doc(&mut self, indent: &str, marker: &str, text: &str) {
        for line in text.trim_end().lines() {
            let line = line.trim_end();
            if line.is_empty() {
                let _ = writeln!(self.out, "{indent}{marker}");
            } else {
                let _ = writeln!(self.out, "{indent}{marker} {line}");
            }
        }
    }

    /// The constant of the interface's style `style`.  A group interface's name, like
    /// `expander+`, is put as `EXPANDER_GROUP`.
    fn style_constant(&self, style: &str) -> String {
        let iface = &self.mapping.iface;
        let iface = match iface.strip_suffix('+') {
            Some(member) => format!("{}_GROUP", constant_case(member)),
            None => constant_case(iface),
        };
        format!("{iface}_STYLE_{}", constant_case(style))
    }

    /// The name of the constant whose key, in the mapping, is `key`.
    fn constant(&self, key: &str) -> String {
        format!("{}_{key}", self.mapping.prefix)
    }

    /// The module's documentation and imports.
    fn header(&mut self) {
        let m = self.mapping;
        let module = self.module;
        self.doc("", "//!", &m.module_doc);
        self.doc(
            "",
            "//!",
            &format!(
                "\nGenerated from the widget mapping `{module}.yml`: edit the mapping, and \
                 generate this\nfile again, rather than editing it."
            ),
        );
        self.out
            .push_str("\nuse std::sync::Arc;\n\nuse dioxus::prelude::*;\n");
    }

    /// The constants of the styles: of each dimension's values, each style, and all of
    /// them.
    fn styles(&mut self) {
        let m = self.mapping;
        let iface = &m.iface;
        let mut styles: Vec<String> = m.styles.clone();
        let mut combinations = vec![m.style_prefix.clone().unwrap_or_default()];
        let after = match &m.style_prefix {
            Some(prefix) => format!(", after `{prefix}-`"),
            None => String::new(),
        };
        for (index, (key, values)) in m.style_dimensions.iter().enumerate() {
            let values = values.values();
            let list = values
                .iter()
                .map(|v| format!("{v:?}"))
                .collect::<Vec<_>>()
                .join(", ");
            self.out.push('\n');
            self.doc(
                "",
                "///",
                &format!(
                    "The values of the {} part of a `{iface}` style{after}, separated from \
                     the others by `-`.",
                    ordinal(index)
                ),
            );
            let _ = writeln!(
                self.out,
                "pub const {}: [&str; {}] = [{list}];",
                self.constant(key),
                values.len()
            );
            combinations = combinations
                .iter()
                .flat_map(|prefix| {
                    values.iter().map(move |value| {
                        if prefix.is_empty() {
                            (*value).to_owned()
                        } else {
                            format!("{prefix}-{value}")
                        }
                    })
                })
                .collect();
        }
        if !m.style_dimensions.is_empty() {
            styles.extend(combinations);
        }
        for style in &styles {
            self.out.push('\n');
            self.doc("", "///", &format!("The `{iface}` style `{style}`."));
            let _ = writeln!(
                self.out,
                "pub const {}: &str = {style:?};",
                self.style_constant(style)
            );
        }
        let list = styles
            .iter()
            .map(|style| self.style_constant(style))
            .collect::<Vec<_>>()
            .join(", ");
        self.out.push('\n');
        self.doc("", "///", "Every style that the widget is registered for.");
        let _ = writeln!(
            self.out,
            "pub const {}_STYLES: [&str; {}] = [{list}];",
            m.prefix,
            styles.len()
        );
    }

    /// The constants of the properties.
    fn props(&mut self) {
        let m = self.mapping;
        for (key, prop) in &m.props {
            if prop.name == "class" {
                continue;
            }
            let doc = match &prop.doc {
                Some(doc) => doc.clone(),
                None => {
                    let attribute = m
                        .root
                        .attributes
                        .iter()
                        .find(|(_, value)| *value == key)
                        .map(|(name, _)| name.as_str());
                    match attribute {
                        Some(attribute) => format!(
                            "The property `{}` of a `{}` widget, passed on to the `{attribute}` \
                             attribute.",
                            prop.name, m.iface
                        ),
                        None => format!("The property `{}` of a `{}` widget.", prop.name, m.iface),
                    }
                }
            };
            self.out.push('\n');
            self.doc("", "///", &doc);
            let _ = writeln!(
                self.out,
                "pub const {}: &str = {};",
                self.constant(key),
                standard(PROPS, &prop.name)
            );
        }
    }

    /// The constants of the slots, and of all of them but the main slot.
    fn slots(&mut self) {
        let m = self.mapping;
        for (key, slot) in &m.slots {
            let doc = match &slot.doc {
                Some(doc) => format!("Slot: {doc}"),
                None => format!("Slot: `{}`.", slot.name),
            };
            let value = if slot.name.is_empty() {
                "retrace::SLOT_MAIN".to_owned()
            } else {
                format!("{:?}", slot.name)
            };
            self.out.push('\n');
            self.doc("", "///", &doc);
            let _ = writeln!(
                self.out,
                "pub const {}: &str = {value};",
                self.constant(key)
            );
        }
        let named: Vec<String> = m
            .slots
            .iter()
            .filter(|(_, slot)| !slot.name.is_empty())
            .map(|(key, _)| self.constant(key))
            .collect();
        if !named.is_empty() {
            self.out.push('\n');
            self.doc(
                "",
                "///",
                "The slots of the widget besides its main content, in the order they are \
                 listed in its\nmapping.",
            );
            let _ = writeln!(
                self.out,
                "pub const {}_SLOTS: [&str; {}] = [{}];",
                m.prefix,
                named.len(),
                named.join(", ")
            );
        }
    }

    /// The expression of slot `slot`'s constant.
    fn slot(&self, slot: &str) -> String {
        if self.mapping.slots.contains_key(slot) {
            self.constant(slot)
        } else {
            standard(SLOTS, slot)
        }
    }

    /// What the attribute value `value` is.
    fn value(&self, value: &'a str) -> Value<'a> {
        let m = self.mapping;
        if let Some(prop) = m.props.get(value) {
            if prop.name == "class" {
                return Value::Class;
            }
            return Value::Prop(self.constant(value), prop.kind);
        }
        if m.style_dimensions.contains_key(value) {
            return Value::Dimension(value.to_lowercase());
        }
        match value {
            "enabled" => Value::Enabled(true),
            "disabled" => Value::Enabled(false),
            _ => Value::Literal(value),
        }
    }

    /// A literal attribute value as the format string that `rsx!` takes an attribute's
    /// string for: a style dimension's key in braces becomes the local variable of its
    /// value, and other braces are escaped.
    fn template(&self, literal: &str) -> String {
        let mut out = String::new();
        let mut rest = literal;
        while let Some(start) = rest.find(['{', '}']) {
            out.push_str(&rest[..start]);
            let tail = &rest[start..];
            let dimension = tail
                .strip_prefix('{')
                .and_then(|after| after.find('}').map(|end| &after[..end]))
                .filter(|key| self.mapping.style_dimensions.contains_key(*key));
            match dimension {
                Some(key) => {
                    let _ = write!(out, "{{{}}}", key.to_lowercase());
                    rest = &tail[key.len() + 2..];
                }
                None => {
                    out.push_str(if tail.starts_with('{') { "{{" } else { "}}" });
                    rest = &tail[1..];
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// Whether the widget's `enabled` state is used: by an attribute's value, or an
    /// event's condition.
    fn uses_enabled(&self) -> bool {
        fn uses(node: &TagNode) -> bool {
            node.attributes
                .values()
                .any(|v| v == "enabled" || v == "disabled")
                || node.events.values().any(|e| e.when.is_some())
                || node.content.iter().any(|child| match child {
                    Node::Tag(tag) => uses(tag),
                    Node::Slot(_) | Node::Text(_) => false,
                })
        }
        uses(&self.mapping.root)
    }

    /// The renderer.
    fn renderer(&mut self) -> Result<(), MappingError> {
        let m = self.mapping;
        let module = self.module;
        let style = if m.style_dimensions.is_empty() {
            "_style"
        } else {
            "style"
        };
        self.out.push('\n');
        self.doc("", "///", &m.doc);
        let _ = writeln!(
            self.out,
            "pub fn render_{module}(\n    _iface: &str,\n    {style}: &str,\n    element: \
             ReadSignal<retrace_dioxus::ElementRef>,\n) -> Element {{\n    let element = \
             element();"
        );
        if m.focusable {
            self.out
                .push_str("    retrace_dioxus::take_focus_on_request(&element);\n");
        }
        self.reports()?;
        if !m.style_dimensions.is_empty() {
            match &m.style_prefix {
                Some(prefix) => {
                    let _ = writeln!(
                        self.out,
                        "    let mut parts = style.split('-').skip({});",
                        prefix.split('-').count()
                    );
                }
                None => self.out.push_str("    let mut parts = style.split('-');\n"),
            }
            for (key, values) in &m.style_dimensions {
                let variable = key.to_lowercase();
                match values {
                    DimensionValues::List(_) => {
                        let _ = writeln!(
                            self.out,
                            "    let {variable} = parts.next().unwrap_or_default();"
                        );
                    }
                    DimensionValues::Map(values) => {
                        let _ = writeln!(
                            self.out,
                            "    let {variable} = match parts.next().unwrap_or_default() {{"
                        );
                        for (value, attribute) in values {
                            let _ = writeln!(self.out, "        {value:?} => {attribute:?},");
                        }
                        self.out.push_str(
                            "        other => other,
    };
",
                        );
                    }
                }
            }
        }
        if self.uses_enabled() {
            let mut conditions = Vec::new();
            if let Some(prop) = &m.enable_prop {
                conditions.push(format!(
                    "element.prop({}).as_bool().unwrap_or(true)",
                    standard(PROPS, prop)
                ));
            }
            for listener in &m.enable_listeners {
                conditions.push(format!(
                    "element.listens_for({})",
                    standard(INPUTS, listener)
                ));
            }
            if conditions.is_empty() {
                return Err(self.error(
                    "uses `enabled` or `disabled` without an `enable_prop` or `enable_listeners`",
                ));
            }
            let _ = writeln!(
                self.out,
                "    let enabled =\n        {};",
                conditions.join("\n            && ")
            );
        }
        let mut body = String::new();
        self.node(&mut body, &m.root, "        ", true)?;
        for variable in &self.handlers {
            let _ = writeln!(self.out, "    let {variable} = element.clone();");
        }
        let _ = write!(self.out, "    rsx! {{\n{body}    }}\n}}\n");
        Ok(())
    }

    /// The registration of the handler of each DOM event that the widget reports
    /// through the presenter's channel.
    fn reports(&mut self) -> Result<(), MappingError> {
        let m = self.mapping;
        for (name, report) in &m.reports {
            if report.send_event.is_none() && report.send_value.is_none() {
                return Err(self.error(&format!("reports `{name}` as nothing")));
            }
            if report.send_unchecked.is_some() && report.value != ReportValue::Bool {
                return Err(self.error(&format!(
                    "sends an input when `{name}` is false, but it isn't a Boolean"
                )));
            }
            let _ = writeln!(
                self.out,
                "    element.on_dom_event({name:?}, |element, value| {{"
            );
            match report.value {
                ReportValue::Bool => self.out.push_str(
                    "        let Some(checked) = value.as_bool() else {\n\
                     \x20           return;\n\
                     \x20       };\n\
                     \x20       let value = retrace::PropValue::from(checked);\n",
                ),
                ReportValue::Text => self.out.push_str(
                    "        let Some(text) = value.as_str() else {\n\
                     \x20           return;\n\
                     \x20       };\n\
                     \x20       let value = retrace::PropValue::from(text);\n",
                ),
                ReportValue::Number => self.out.push_str(
                    "        let number = value\n\
                     \x20           .as_number()\n\
                     \x20           .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));\n\
                     \x20       let Some(number) = number else {\n\
                     \x20           return;\n\
                     \x20       };\n\
                     \x20       let value = retrace::PropValue::from(number);\n",
                ),
            }
            if let Some(prop) = &report.set_prop {
                if !m.props.contains_key(prop) {
                    return Err(self.error(&format!(
                        "records `{name}` in `{prop}`, which isn't one of its properties"
                    )));
                }
                let _ = writeln!(
                    self.out,
                    "        element.set_user_prop({}, &value);",
                    self.constant(prop)
                );
            }
            if let Some(event) = &report.send_event {
                let input = match &report.send_unchecked {
                    Some(unchecked) => {
                        let _ = writeln!(
                            self.out,
                            "        let input = if checked {{ {} }} else {{ {} }};",
                            standard(INPUTS, event),
                            standard(INPUTS, unchecked)
                        );
                        "input".to_owned()
                    }
                    None => standard(INPUTS, event),
                };
                let _ = writeln!(
                    self.out,
                    "        if element.listens_for({input}) {{\n\
                     \x20           element.send_event({input});\n\
                     \x20       }}"
                );
            }
            if let Some(input) = &report.send_value {
                let input = standard(INPUTS, input);
                let _ = writeln!(
                    self.out,
                    "        if element.listens_for({input}) {{\n\
                     \x20           element.send_value({input}, &value);\n\
                     \x20       }}"
                );
            }
            self.out.push_str("    });\n");
        }
        Ok(())
    }

    /// Append the `rsx!` of `node` to `out`, indented by `indent`.
    fn node(
        &mut self,
        out: &mut String,
        node: &'a TagNode,
        indent: &str,
        root: bool,
    ) -> Result<(), MappingError> {
        let (indent, inner) = match &node.when_slot {
            Some(slot) => {
                let _ = writeln!(
                    out,
                    "{indent}if !element.slot({}).is_empty() {{",
                    self.slot(slot)
                );
                (format!("{indent}    "), true)
            }
            None => (indent.to_owned(), false),
        };
        let attributes = format!("{indent}    ");
        let _ = writeln!(out, "{indent}{} {{", node.tag);
        if root && (self.mapping.focusable || !self.mapping.reports.is_empty()) {
            let _ = writeln!(
                out,
                "{attributes}\"data-retrace-id\": \"{{element.id()}}\","
            );
        }
        if let Some(slot) = &node.slot {
            let _ = writeln!(out, "{attributes}\"slot\": {slot:?},");
        }
        for (name, value) in &node.attributes {
            let expression = match self.value(value) {
                Value::Prop(constant, PropType::Bool) => {
                    format!("retrace_dioxus::flag_attribute(&element, {constant})")
                }
                Value::Prop(constant, PropType::BoolProperty) => {
                    format!("retrace_dioxus::bool_property(&element, {constant})")
                }
                Value::Prop(constant, _) => {
                    format!("retrace_dioxus::text_attribute(&element, {constant})")
                }
                Value::Class => {
                    "Some(element.classes(\"\")).filter(|class| !class.is_empty())".to_owned()
                }
                Value::Dimension(variable) => variable,
                Value::Enabled(true) => "enabled".to_owned(),
                Value::Enabled(false) => "!enabled".to_owned(),
                Value::Literal(literal) => format!("{:?}", self.template(literal)),
            };
            let _ = writeln!(out, "{attributes}{name:?}: {expression},");
        }
        for (name, slot) in &node.slot_attributes {
            let _ = writeln!(
                out,
                "{attributes}{name:?}: retrace_dioxus::slot_text(&element, {}),",
                self.slot(slot)
            );
        }
        for (event, mapping) in &node.events {
            let Some((_, kind)) = EVENTS.iter().find(|(name, _)| *name == event) else {
                return Err(self.error(&format!("reports the unknown event `{event}`")));
            };
            let variable = format!("on_{}", event.replace('-', "_"));
            if self.handlers.contains(&variable) {
                return Err(self.error(&format!("reports the event `{event}` twice")));
            }
            let input = standard(INPUTS, &mapping.send_event);
            let mut condition = match mapping.when.as_deref() {
                None => String::new(),
                Some("enabled") => "enabled && ".to_owned(),
                Some("disabled") => "!enabled && ".to_owned(),
                Some(other) => {
                    return Err(self.error(&format!(
                        "reports `{event}` when `{other}`, which isn't `enabled` or `disabled`"
                    )));
                }
            };
            let _ = write!(condition, "{variable}.listens_for({input})");
            let parameter = if mapping.stop { "event" } else { "_" };
            let _ = writeln!(
                out,
                "{attributes}on{event}: move |{parameter}: {kind}| {{\n\
                 {attributes}    if {condition} {{"
            );
            if mapping.stop {
                let _ = writeln!(out, "{attributes}        event.stop_propagation();");
            }
            let _ = writeln!(
                out,
                "{attributes}        {variable}.send_event({input});\n\
                 {attributes}    }}\n{attributes}}},"
            );
            self.handlers.push(variable);
        }
        for child in &node.content {
            match child {
                Node::Tag(tag) => self.node(out, tag, &attributes, false)?,
                Node::Slot(slot) => {
                    let _ = writeln!(
                        out,
                        "{attributes}{{element.slot({}).render()}}",
                        self.slot(&slot.slot)
                    );
                }
                Node::Text(text) => {
                    if !self.mapping.props.contains_key(&text.text) {
                        return Err(self.error(&format!(
                            "renders the text of `{}`, which isn't one of its properties",
                            text.text
                        )));
                    }
                    let _ = writeln!(
                        out,
                        "{attributes}{{retrace_dioxus::text_attribute(&element, {})}}",
                        self.constant(&text.text)
                    );
                }
            }
        }
        let _ = writeln!(out, "{indent}}}");
        if inner {
            let outer = &indent[..indent.len() - 4];
            let _ = writeln!(out, "{outer}}}");
        }
        Ok(())
    }

    /// `register`.
    fn register(&mut self, install_fn: &str) {
        let m = self.mapping;
        let installed = m
            .install
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let doc = if installed.is_empty() {
            format!(
                "Register the widget for each style in [`{}_STYLES`], with `registration`.",
                m.prefix
            )
        } else {
            format!(
                "Register the widget for each style in [`{}_STYLES`], with `registration`, and \
                 install\nwhat it is made of: {installed}.",
                m.prefix
            )
        };
        self.out.push('\n');
        self.doc("", "///", &doc);
        self.out.push_str(
            "pub(crate) fn register(registration: &mut dyn \
             retrace_dioxus::DioxusAppRegistration) {\n",
        );
        for name in &m.install {
            let _ = writeln!(self.out, "    {install_fn}(registration, {name:?});");
        }
        let _ = writeln!(
            self.out,
            "    for style in {}_STYLES {{\n        registration.register({}, style, \
             Arc::new(render_{}));\n    }}\n}}",
            m.prefix,
            standard(IFACES, &m.iface),
            self.module
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_put_in_constant_case() {
        assert_eq!(constant_case("booleanInput"), "BOOLEAN_INPUT");
        assert_eq!(constant_case("neutral-xs"), "NEUTRAL_XS");
        assert_eq!(constant_case("page"), "PAGE");
    }

    #[test]
    fn standard_names_are_their_constants() {
        assert_eq!(standard(SLOTS, "label"), "retrace::SLOT_LABEL");
        assert_eq!(standard(INPUTS, "f+"), "retrace::INPUT_FOCUS");
        assert_eq!(standard(SLOTS, "start"), "\"start\"");
    }

    #[test]
    fn the_widgets_module_declares_reexports_and_registers_them() {
        let source = generate_widgets_module(&["button", "page_layout"]).unwrap();
        assert!(
            source.contains("mod button;\nmod page_layout;\n"),
            "{source}"
        );
        assert!(
            source.contains("pub use button::*;\npub use page_layout::*;\n"),
            "{source}"
        );
        assert!(
            source.contains(
                "    button::register(registration);\n    page_layout::register(registration);\n}"
            ),
            "{source}"
        );
        assert!(generate_widgets_module(&["Page-Layout"]).is_err());
    }

    #[test]
    fn literals_use_style_dimensions_and_escape_other_braces() {
        let yaml = "iface: container\nmodule_doc: X.\ndoc: X.\nprefix: X\n\
                    style_prefix: x\nstyle_dimensions:\n  SIZES: [s, m]\nroot:\n  tag: div\n\
                    \x20 attributes:\n    style: \"a {SIZES} {b} c\"\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        assert!(
            source.contains("\"style\": \"a {sizes} {{b}} c\","),
            "{source}"
        );
        assert!(source.contains("style.split('-').skip(1)"), "{source}");
        assert!(source.contains("\"x-s\""), "{source}");
    }

    #[test]
    fn mapped_dimension_values_and_property_text_are_rendered() {
        let yaml = "iface: display\nmodule_doc: X.\ndoc: X.\nprefix: X\n\
                    style_dimensions:\n  SIDES:\n    h: horizontal\n    v: vertical\n\
                    props:\n  PROP_TEXT:\n    name: text\nroot:\n  tag: div\n\
                    \x20 attributes:\n    side: SIDES\n  content:\n    - text: PROP_TEXT\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        assert!(
            source.contains("\"h\" => \"horizontal\",\n        \"v\" => \"vertical\","),
            "{source}"
        );
        assert!(
            source.contains("pub const X_SIDES: [&str; 2] = [\"h\", \"v\"];"),
            "{source}"
        );
        assert!(
            source.contains("{retrace_dioxus::text_attribute(&element, X_PROP_TEXT)}"),
            "{source}"
        );
        let unknown = yaml.replace("- text: PROP_TEXT", "- text: PROP_OTHER");
        assert!(generate_widget(&unknown, "x", "install").is_err());
    }

    #[test]
    fn a_report_records_its_property_and_picks_its_input() {
        let yaml = "iface: expander+\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
                    props:\n  PROP_EXPANDED:\n    name: expanded\n    type: bool\n\
                    reports:\n  expanded:\n    value: bool\n    send_event: \"+\"\n\
                    \x20   send_unchecked: \"-\"\n    set_prop: PROP_EXPANDED\n\
                    root:\n  tag: div\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        // A group interface's styles, and a standard property's constant.
        assert!(
            source.contains("pub const EXPANDER_GROUP_STYLE_X: &str = \"x\";"),
            "{source}"
        );
        assert!(
            source.contains("pub const X_PROP_EXPANDED: &str = retrace::PROP_EXPANDED;"),
            "{source}"
        );
        for line in [
            "element.on_dom_event(\"expanded\", |element, value| {",
            "let Some(checked) = value.as_bool() else {",
            "element.set_user_prop(X_PROP_EXPANDED, &value);",
            "let input = if checked { retrace::INPUT_EXPAND } else { retrace::INPUT_COLLAPSE };",
            "if element.listens_for(input) {",
            "element.send_event(input);",
            // The channel finds the element by its ID.
            "\"data-retrace-id\": \"{element.id()}\",",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
        // Only a Boolean has an input for false.
        let text = yaml.replace("value: bool", "value: text");
        assert!(generate_widget(&text, "x", "install").is_err());
    }

    #[test]
    fn a_mapping_without_styles_is_an_error() {
        let yaml = "iface: x\nmodule_doc: X.\ndoc: X.\nprefix: X\nroot:\n  tag: div\n";
        let error = generate_widget(yaml, "x", "install").unwrap_err();
        assert_eq!(
            error.to_string(),
            "the mapping x has no styles or style dimensions"
        );
    }
}
