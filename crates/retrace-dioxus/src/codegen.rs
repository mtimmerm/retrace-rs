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
/// The values of the HTML elements' attributes, of their text, and of the conditions
/// they are rendered on, are [`ValueExpression`]s, computed from the element as it is
/// rendered.  Names in a mapping are resolved like this:
///
/// - A property (in a `prop` expression, or an event's
///   [`set_prop`](EventMapping::set_prop)) is one of the [`props`](Self::props)' keys,
///   or else the name of a property, such as `value`, which is one of Retrace's
///   standard properties (`retrace_core::PROP_VALUE`) if it has that name.
/// - A slot (in a [`SlotNode`], or a `slot` or `has` expression) is one of the
///   [`slots`](Self::slots)' keys, or else the name of a slot, such as `label`, which is
///   one of Retrace's standard slots (`retrace_core::SLOT_LABEL`) if it has that name.
/// - An event's name ([`EventMapping::send_event`]) is one of Retrace's standard
///   inputs, such as `c` (`retrace_core::INPUT_CLICK`), or a custom one.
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
    /// Whether the widget takes the input focus when the application asks it to: the
    /// HTML element whose `data-retrace-id` attribute is the element's ID (`[id]`) is
    /// the one that takes it.
    #[serde(default)]
    pub focusable: bool,
    /// The properties that the widget passes on, by the name of their constants, without
    /// the prefix, as in `PROP_APPEARANCE`.  A property named `class` is the element's
    /// `class` (`PROP_CLASS`), which has no constant of its own.  The constant of one
    /// named for one of Retrace's standard properties, like `expanded`, is that
    /// property's (`retrace_core::PROP_EXPANDED`).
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
    /// The DOM events that the widget reports through the presenter's
    /// [DOM event channel](crate::dom_events), by the name they are reported with, as
    /// in `value`: a component library's script reports them for the HTML element whose
    /// `data-retrace-id` attribute is the element's ID (`[id]`).  Each must have a
    /// [`value`](EventMapping::value), and none of [`when`](EventMapping::when),
    /// [`stop`](EventMapping::stop), [`prevent`](EventMapping::prevent), and
    /// [`key`](EventMapping::key), which are for HTML events.
    #[serde(default)]
    pub reports: IndexMap<String, EventMapping>,
    /// The values that the widget provides to the widgets rendered in it, by name: what
    /// `[context, NAME]` is in them, like the name that a radio group's buttons share.
    /// They are computed when the widget is first rendered.
    #[serde(default)]
    pub provides: IndexMap<String, ValueExpression>,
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
        self.entries().into_iter().map(|(value, _)| value).collect()
    }

    /// The values, as they are in styles, each with the attribute value it stands for.
    fn entries(&self) -> Vec<(&str, &str)> {
        match self {
            Self::List(values) => values.iter().map(|v| (v.as_str(), v.as_str())).collect(),
            Self::Map(values) => values
                .iter()
                .map(|(v, a)| (v.as_str(), a.as_str()))
                .collect(),
        }
    }
}

/// The styles of `mapping`'s [`style_dimensions`](WidgetMapping::style_dimensions): every
/// combination of their values, in order, joined by `-` after the
/// [`style_prefix`](WidgetMapping::style_prefix), each with the attribute values that its
/// values stand for, one for each dimension.
fn dimension_styles(mapping: &WidgetMapping) -> Vec<(String, Vec<&str>)> {
    let mut combinations = vec![(mapping.style_prefix.clone().unwrap_or_default(), Vec::new())];
    for values in mapping.style_dimensions.values() {
        let entries = values.entries();
        combinations = combinations
            .iter()
            .flat_map(|(prefix, attributes)| {
                entries.iter().map(move |(value, attribute)| {
                    let style = if prefix.is_empty() {
                        (*value).to_owned()
                    } else {
                        format!("{prefix}-{value}")
                    };
                    let mut attributes = attributes.clone();
                    attributes.push(*attribute);
                    (style, attributes)
                })
            })
            .collect();
    }
    combinations
}

/// A property that a widget passes on: see [`WidgetMapping::props`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropMapping {
    /// The property's name, as in `mobileBreakpoint`.
    pub name: String,
    /// The documentation of the property's constant.
    pub doc: Option<String>,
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

/// What a widget renders: an HTML element, the content of a slot, or text.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Node {
    /// An HTML element.
    Tag(Box<TagNode>),
    /// The content of a slot.
    Slot(SlotNode),
    /// Text.
    Text(TextNode),
}

/// Text, rendered in place: the text of a value, and nothing for null.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextNode {
    /// The value whose text is rendered, as in `[prop, PROP_TEXT]`.
    pub text: ValueExpression,
}

/// An HTML element that a widget renders.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagNode {
    /// The element's tag, as in `wa-button`.
    pub tag: String,
    /// What must be [truthy](crate::truthy) for the element to be rendered at all, as
    /// in `[has, label]`.
    pub when: Option<ValueExpression>,
    /// The element's attributes, by name, with their values.  A null value leaves the
    /// attribute out.
    #[serde(default)]
    pub attributes: IndexMap<String, ValueExpression>,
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

/// An event that a widget reports to the application, when the application listens for
/// it: an HTML event (see [`TagNode::events`]), or a DOM event reported through the
/// presenter's channel (see [`WidgetMapping::reports`]).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventMapping {
    /// For an HTML event: what must be [truthy](crate::truthy), when the element was
    /// last rendered, for the event to be reported, as in `[enabled]`.  Always, if it
    /// isn't set.
    pub when: Option<ValueExpression>,
    /// For an HTML event: whether it stops propagating when it is reported.
    #[serde(default)]
    pub stop: bool,
    /// For an HTML event: whether its default action is prevented, whether or not it is
    /// reported, as for the click of a link that acts as a button, which goes nowhere.
    #[serde(default)]
    pub prevent: bool,
    /// For a keyboard event: the key it must be for, as Dioxus names it, as in `" "` for
    /// the space bar, or `Enter`, or a list of them, as in `[" ", Enter]`, for any of
    /// them.  The event is ignored, and its default action isn't prevented, for any other
    /// key.
    pub key: Option<Keys>,
    /// What the event's value is: for an HTML event, the HTML element's, which only a
    /// form event (`input` or `change`) has, unless the value is
    /// [`checked`](EventValue::Checked); for a reported DOM event, the value reported.
    /// An event whose value isn't one is ignored.
    pub value: Option<EventValue>,
    /// For an HTML event, instead of a [`value`](Self::value) read from it: its value,
    /// computed when the element was last rendered, as in `[not, [prop, PROP_EXPANDED]]`,
    /// which toggles an expander, or `[add, [prop, PROP_PAGE_NUMBER], 1]`, the next page.
    /// It is [truthy](crate::truthy) or not for
    /// [`send_unchecked`](Self::send_unchecked).
    pub computed: Option<ValueExpression>,
    /// The input event that is sent to the application, as in `c`: with
    /// [`send_unchecked`](Self::send_unchecked), only when the value is `true`.
    pub send_event: Option<String>,
    /// For a Boolean value: the input event that is sent instead of
    /// [`send_event`](Self::send_event) when it is `false`, as in `-` for an expander
    /// whose `+` is sent when it is `true`.
    pub send_unchecked: Option<String>,
    /// The input value that is sent to the application with the event's value, as in
    /// `=` (`retrace_core::INPUT_VALUE`).
    pub send_value: Option<String>,
    /// The property that is the event's value, as the user changed it (see
    /// [`WidgetMapping`]).  The event records it (see `ElementRef::set_user_prop`),
    /// whether or not the application listens for it.
    pub set_prop: Option<String>,
}

/// The keys that a keyboard event must be for: see [`EventMapping::key`].
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Keys {
    /// One key.
    One(String),
    /// Any of these keys.
    Any(Vec<String>),
}

impl Keys {
    /// The keys.
    fn keys(&self) -> Vec<&str> {
        match self {
            Self::One(key) => vec![key.as_str()],
            Self::Any(keys) => keys.iter().map(String::as_str).collect(),
        }
    }
}

/// What an event's value is: see [`EventMapping::value`].
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EventValue {
    /// A Boolean: for an HTML event, whether the HTML element (a check box) is checked.
    Bool,
    /// A string.
    Text,
    /// A number, or a string of one.
    Number,
    /// For an HTML event, of any kind: always `true`, as for the `change` of a radio
    /// button, which only happens when it is checked, or the `click` of a button that
    /// selects the option it stands for.
    Checked,
}

/// A value in a widget mapping, computed from the element as it is rendered, as a
/// `retrace_core::PropValue`: a literal, or an operation on other values.
///
/// A string, a Boolean, or a number is that value.  A list is an operation, like an
/// s-expression: its first item is the operation's name, and the others are its
/// arguments.  The operations are:
///
/// | Operation | Value |
/// |---|---|
/// | `[prop, P]` | The element's property `P` (see [`WidgetMapping`]), as it is: null if it isn't set. |
/// | `[slot, S]` | The text of the element's slot `S`: its runs of text, concatenated, leaving out its elements; null if there is none. |
/// | `[has, S]` | Whether the element's slot `S` has any content. |
/// | `[id]` | The element's ID. |
/// | `[context, N]` | The value named `N` that a widget around the element's [provides](WidgetMapping::provides), or null. |
/// | `[enabled]` | Whether the element is enabled (see [`enable_prop`](WidgetMapping::enable_prop) and [`enable_listeners`](WidgetMapping::enable_listeners)). |
/// | `[dimension, D]` | The value of the style dimension `D` (one of the [`style_dimensions`](WidgetMapping::style_dimensions)' keys) in the element's style, as its attribute value. |
/// | `[..., X...]` | The text of the values that isn't empty, separated by spaces, as for a list of classes; null if there is none. |
/// | `[px, X]` | `X` as a CSS length: a number is a number of pixels, as in `600px`, and a string is as it is; null for anything else, and for an empty string. |
/// | `[add, X...]` | The sum of the values, which are numbers, or strings of them; null if any isn't, as with a property that isn't set. |
/// | `[concat, X...]` | The text of the values, concatenated; null if any is null. |
/// | `[if, C, T, E]` | `T` if `C` is [truthy](crate::truthy), and otherwise `E`, or null without one. |
/// | `[bool, X]` | Whether `X` is truthy, as a Boolean: for an attribute that is never left out, like `checked`. |
/// | `[not, X]` | Whether `X` isn't truthy. |
/// | `[and, X...]` | Whether every value is truthy. |
/// | `[or, X...]` | The first truthy value; null if none is. |
/// | `[eq, X, Y]` | Whether the values have the same text. |
/// | `[lt, X, Y]` | Whether `X` is less than `Y`, which are numbers, or strings of them; false if either isn't. |
/// | `[match, X, K, V..., D]` | The value `V` after the literal `K` that is the text of `X`, or else the default `D`, or null without one. |
/// | `[flag, X]` | An empty string if `X` is truthy, and otherwise null: for a web component's boolean attribute, which is on whenever it is present. |
///
/// An attribute's value is passed on as it is: a string, a number as text, or a
/// Boolean, which Dioxus sets or removes for one of HTML's own boolean attributes, like
/// `disabled`.  A null value leaves the attribute out.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ValueExpression {
    /// A Boolean.
    Bool(bool),
    /// A number.
    Number(f64),
    /// A string.
    Text(String),
    /// An operation: its name, then its arguments.
    List(Vec<ValueExpression>),
}

impl ValueExpression {
    /// Whether the expression is, or contains, the operation `[op, arg]`, or `[op]`
    /// without an argument.
    fn contains(&self, op: &str, arg: Option<&str>) -> bool {
        let Self::List(items) = self else {
            return false;
        };
        let matches = match items.as_slice() {
            [Self::Text(name)] => name == op && arg.is_none(),
            [Self::Text(name), Self::Text(value)] => name == op && arg == Some(value),
            _ => false,
        };
        matches || items.iter().any(|item| item.contains(op, arg))
    }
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
/// source of the module `module` of a component library, which defines constants for the
/// widget's styles, properties, and slots, the widget's renderer, `render_<module>`, and
/// `register`, which registers the renderer for each of the widget's styles.
///
/// `install_fn` is the path of the component library's function that installs what a
/// widget is made of, as in `crate::assets::install_component`: `register` calls it
/// with the registration and each of the mapping's [`install`](WidgetMapping::install)
/// names.
///
/// The code uses `dioxus::prelude`, `retrace_core`, and `retrace_dioxus`.  It is laid out as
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
        locals: Vec::new(),
        uses_enabled: false,
    }
    .generate(install_fn)
}

/// Generate the module that contains the modules of generated widgets, `modules` (see
/// [`generate_widget`]): it declares them, re-exports everything in them, and defines
/// `register`, which registers all of them, in order.  A component library declares it as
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
    /// Rust's keywords, strict and reserved, which can't be a module's name.
    const KEYWORDS: &[&str] = &[
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
        "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final",
        "gen", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
    ];
    let valid = !KEYWORDS.contains(&module)
        && module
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
            "`{module}` can't be a module's name: it must be a Rust identifier in snake case, \
             and not a keyword"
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
    ("pagenum", "IFACE_PAGE_NUM"),
    ("expander", "IFACE_EXPANDER"),
    ("button", "IFACE_BUTTON"),
    ("boolean", "IFACE_BOOLEAN"),
    ("number", "IFACE_NUMBER"),
    ("string", "IFACE_STRING"),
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
        Some((_, constant)) => format!("retrace_core::{constant}"),
        None => format!("{name:?}"),
    }
}

/// `name` in constant case: `stringFormatter` is `STRING_FORMATTER`, `neutral-xs` is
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

/// Whether `node`, or an HTML element in it, has the element's ID as its
/// `data-retrace-id` attribute.
fn has_id(node: &TagNode) -> bool {
    let id = ValueExpression::List(vec![ValueExpression::Text("id".to_owned())]);
    node.attributes.get("data-retrace-id") == Some(&id)
        || node.content.iter().any(|child| match child {
            Node::Tag(tag) => has_id(tag),
            Node::Slot(_) | Node::Text(_) => false,
        })
}

/// The ordinal of `index`, counting from zero: "first", "second", ...
fn ordinal(index: usize) -> String {
    const ORDINALS: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
    ORDINALS
        .get(index)
        .map_or_else(|| format!("{}th", index + 1), |o| (*o).to_owned())
}

/// A compiled [`ValueExpression`]: a Rust expression of its value.
enum Compiled {
    /// A `retrace_core::PropValue`.
    Value(String),
    /// A `bool`, for an expression whose value is always a Boolean.
    Bool(String),
}

impl Compiled {
    /// The expression as a `retrace_core::PropValue`.
    fn value(self) -> String {
        match self {
            Self::Value(value) => value,
            Self::Bool(test) => format!("retrace_core::PropValue::from({test})"),
        }
    }

    /// The expression as a `bool`: whether its value is [truthy](crate::truthy).
    fn test(self) -> String {
        match self {
            Self::Value(value) => format!("retrace_dioxus::truthy(&{value})"),
            Self::Bool(test) => test,
        }
    }

    /// The expression as a `bool` that can be negated, or combined with `&&`.
    fn operand(self) -> String {
        let test = self.test();
        if test.contains(' ') {
            format!("({test})")
        } else {
            test
        }
    }
}

/// The state of generating a widget's code.
struct Generator<'a> {
    mapping: &'a WidgetMapping,
    module: &'a str,
    out: String,
    /// The local variable of each event handler's clone of the element, in the order
    /// they are rendered.
    handlers: Vec<String>,
    /// The other local variables of the renderer that the elements' events use, with
    /// their values: whether each event is reported.
    locals: Vec<(String, String)>,
    /// Whether the widget's `enabled` state is used.
    uses_enabled: bool,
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

    /// The constant of the interface's style `style`, named after the interface's
    /// constant: `pagenum`'s (`IFACE_PAGE_NUM`) are `PAGE_NUM_STYLE_...`.  An interface
    /// that isn't a standard one is put in constant case, with a group interface's name,
    /// like `expander+`, put as `EXPANDER_GROUP`.
    fn style_constant(&self, style: &str) -> String {
        let iface = &self.mapping.iface;
        let iface = match IFACES.iter().find(|(name, _)| name == iface) {
            Some((_, constant)) => constant.trim_start_matches("IFACE_").to_owned(),
            None => match iface.strip_suffix('+') {
                Some(member) => format!("{}_GROUP", constant_case(member)),
                None => constant_case(iface),
            },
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
        }
        if !m.style_dimensions.is_empty() {
            styles.extend(dimension_styles(m).into_iter().map(|(style, _)| style));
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
                        .find(|(_, value)| value.contains("prop", Some(key)))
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
                "retrace_core::SLOT_MAIN".to_owned()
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

    /// The expression of the constant of property `prop`: see [`WidgetMapping`].
    fn prop(&self, prop: &str) -> String {
        let name = self
            .mapping
            .props
            .get(prop)
            .map_or(prop, |p| p.name.as_str());
        if name == "class" {
            "retrace_dioxus::PROP_CLASS".to_owned()
        } else if self.mapping.props.contains_key(prop) {
            self.constant(prop)
        } else {
            standard(PROPS, prop)
        }
    }

    /// The Rust expression of the value of `expression`: a `retrace_core::PropValue`,
    /// computed from `element`, the element's `ElementRef`, and the renderer's locals.
    fn expression(&mut self, expression: &ValueExpression) -> Result<String, MappingError> {
        Ok(self.compile(expression)?.value())
    }

    /// The Rust expression of whether `expression` is [truthy](crate::truthy): a `bool`.
    fn test(&mut self, expression: &ValueExpression) -> Result<String, MappingError> {
        Ok(self.compile(expression)?.test())
    }

    /// Compile `expression`: see [`expression`](Self::expression).
    fn compile(&mut self, expression: &ValueExpression) -> Result<Compiled, MappingError> {
        const VALUE: &str = "retrace_core::PropValue";
        let items = match expression {
            ValueExpression::Bool(flag) => return Ok(Compiled::Bool(flag.to_string())),
            ValueExpression::Number(number) => {
                return Ok(Compiled::Value(format!("{VALUE}::from({number:?}_f64)")));
            }
            ValueExpression::Text(text) => {
                return Ok(Compiled::Value(format!("{VALUE}::from({text:?})")));
            }
            ValueExpression::List(items) => items,
        };
        let Some((ValueExpression::Text(op), args)) = items.split_first() else {
            return Err(self.error(&format!(
                "has the operation {expression:?}, which doesn't start with its name"
            )));
        };
        // The name that is the only argument, as in `[prop, PROP_VALUE]`.
        let name = |this: &Self| match args {
            [ValueExpression::Text(name)] => Ok(name.as_str()),
            _ => Err(this.error(&format!("has `{op}` without a single name to apply it to"))),
        };
        let values = |this: &mut Self| -> Result<Vec<String>, MappingError> {
            args.iter().map(|arg| this.expression(arg)).collect()
        };
        Ok(match op.as_str() {
            "prop" => Compiled::Value(format!("element.prop({})", self.prop(name(self)?))),
            "slot" => Compiled::Value(format!(
                "retrace_dioxus::slot_value(&element, {})",
                self.slot(name(self)?)
            )),
            "has" => Compiled::Bool(format!(
                "!element.slot({}).is_empty()",
                self.slot(name(self)?)
            )),
            "context" => {
                Compiled::Value(format!("retrace_dioxus::context_value({:?})", name(self)?))
            }
            "id" if args.is_empty() => {
                Compiled::Value(format!("{VALUE}::from(f64::from(element.id()))"))
            }
            "enabled" if args.is_empty() => {
                self.uses_enabled = true;
                Compiled::Bool("enabled".to_owned())
            }
            "dimension" => {
                let key = name(self)?;
                if !self.mapping.style_dimensions.contains_key(key) {
                    return Err(self.error(&format!(
                        "uses the dimension `{key}`, which isn't one of its style dimensions"
                    )));
                }
                Compiled::Value(format!("{VALUE}::from({})", key.to_lowercase()))
            }
            "..." => Compiled::Value(format!(
                "retrace_dioxus::join_words(&[{}])",
                values(self)?.join(", ")
            )),
            "add" if !args.is_empty() => Compiled::Value(format!(
                "retrace_dioxus::sum(&[{}])",
                values(self)?.join(", ")
            )),
            "concat" => Compiled::Value(format!(
                "retrace_dioxus::concat(&[{}])",
                values(self)?.join(", ")
            )),
            "or" if !args.is_empty() => {
                let compiled = args
                    .iter()
                    .map(|arg| self.compile(arg))
                    .collect::<Result<Vec<_>, MappingError>>()?;
                if compiled.iter().all(|c| matches!(c, Compiled::Bool(_))) {
                    // Booleans: whether any is true.
                    let tests: Vec<String> = compiled.into_iter().map(Compiled::operand).collect();
                    Compiled::Bool(tests.join(" || "))
                } else {
                    let values: Vec<String> = compiled.into_iter().map(Compiled::value).collect();
                    Compiled::Value(format!(
                        "retrace_dioxus::first_truthy([{}])",
                        values.join(", ")
                    ))
                }
            }
            "and" if !args.is_empty() => {
                let tests = args
                    .iter()
                    .map(|arg| Ok(self.compile(arg)?.operand()))
                    .collect::<Result<Vec<_>, MappingError>>()?;
                Compiled::Bool(tests.join(" && "))
            }
            "bool" if args.len() == 1 => Compiled::Bool(self.test(&args[0])?),
            "px" if args.len() == 1 => Compiled::Value(format!(
                "retrace_dioxus::css_length(&{})",
                self.expression(&args[0])?
            )),
            "not" if args.len() == 1 => {
                Compiled::Bool(format!("!{}", self.compile(&args[0])?.operand()))
            }
            "flag" if args.len() == 1 => Compiled::Value(format!(
                "if {} {{ {VALUE}::from(\"\") }} else {{ {VALUE}::Null }}",
                self.test(&args[0])?
            )),
            "lt" if args.len() == 2 => Compiled::Bool(format!(
                "retrace_dioxus::less_than(&{}, &{})",
                self.expression(&args[0])?,
                self.expression(&args[1])?
            )),
            "eq" if args.len() == 2 => Compiled::Bool(format!(
                "retrace_dioxus::text_of(&{}) == retrace_dioxus::text_of(&{})",
                self.expression(&args[0])?,
                self.expression(&args[1])?
            )),
            "if" if matches!(args.len(), 2 | 3) => {
                let otherwise = match args.get(2) {
                    Some(arg) => self.expression(arg)?,
                    None => format!("{VALUE}::Null"),
                };
                Compiled::Value(format!(
                    "if {} {{ {} }} else {{ {otherwise} }}",
                    self.test(&args[0])?,
                    self.expression(&args[1])?
                ))
            }
            "match" if !args.is_empty() => {
                let mut arms = String::new();
                let mut cases = args[1..].chunks_exact(2);
                for case in cases.by_ref() {
                    let ValueExpression::Text(key) = &case[0] else {
                        return Err(self.error("has a `match` case that isn't a literal string"));
                    };
                    let _ = write!(arms, "Some({key:?}) => {}, ", self.expression(&case[1])?);
                }
                let default = match cases.remainder() {
                    [default] => self.expression(default)?,
                    _ => format!("{VALUE}::Null"),
                };
                Compiled::Value(format!(
                    "match retrace_dioxus::text_of(&{}).as_deref() {{ {arms}_ => {default} }}",
                    self.expression(&args[0])?
                ))
            }
            _ => {
                return Err(self.error(&format!(
                    "has the operation {expression:?}, which isn't one that it knows, with \
                     those arguments"
                )));
            }
        })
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
        // The body first, to find what it uses.
        let mut body = String::new();
        self.node(&mut body, &m.root, "        ")?;
        let mut provides = Vec::new();
        for (name, value) in &m.provides {
            provides.push(format!("({name:?}, {})", self.expression(value)?));
        }
        let mut reports = String::new();
        for (name, report) in &m.reports {
            if report.value.is_none()
                || report.when.is_some()
                || report.stop
                || report.prevent
                || report.key.is_some()
                || report.computed.is_some()
            {
                return Err(self.error(&format!(
                    "reports `{name}` without a value, or with `when`, `stop`, `prevent`, \
                     `key`, or `computed`"
                )));
            }
            let _ = writeln!(
                reports,
                "    element.on_dom_event({name:?}, |element, value| {{"
            );
            self.input(
                &mut reports,
                "        ",
                "element",
                name,
                report,
                false,
                "",
                None,
            )?;
            reports.push_str("    });\n");
        }
        if (m.focusable || !m.reports.is_empty()) && !has_id(&m.root) {
            return Err(self.error(
                "takes the focus or reports DOM events, but no HTML element has the element's \
                 ID as its `data-retrace-id` attribute",
            ));
        }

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
        self.out.push_str(&reports);
        if !m.style_dimensions.is_empty() {
            // The values of the style's dimensions, found by the whole style, rather than
            // by splitting it at `-`, which a value may contain, as an icon's name does:
            // empty for a style that isn't one of their combinations.
            let variables: Vec<String> = m
                .style_dimensions
                .keys()
                .map(|k| k.to_lowercase())
                .collect();
            let tuple = |items: Vec<String>| {
                if items.len() == 1 {
                    items.into_iter().next().unwrap_or_default()
                } else {
                    format!("({})", items.join(", "))
                }
            };
            let _ = writeln!(
                self.out,
                "    let {} = match {style} {{",
                tuple(variables.clone())
            );
            for (name, attributes) in dimension_styles(m) {
                let values = attributes.iter().map(|a| format!("{a:?}")).collect();
                let _ = writeln!(self.out, "        {name:?} => {},", tuple(values));
            }
            let _ = writeln!(
                self.out,
                "        _ => {},\n    }};",
                tuple(variables.iter().map(|_| "\"\"".to_owned()).collect())
            );
        }
        if self.uses_enabled {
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
                return Err(
                    self.error("uses `enabled` without an `enable_prop` or `enable_listeners`")
                );
            }
            let _ = writeln!(
                self.out,
                "    let enabled =\n        {};",
                conditions.join("\n            && ")
            );
        }
        for (variable, value) in &self.locals {
            let _ = writeln!(self.out, "    let {variable} = {value};");
        }
        if !provides.is_empty() {
            let _ = writeln!(
                self.out,
                "    retrace_dioxus::provide_values(&[{}]);",
                provides.join(", ")
            );
        }
        for variable in &self.handlers {
            let _ = writeln!(self.out, "    let {variable} = element.clone();");
        }
        let _ = write!(self.out, "    rsx! {{\n{body}    }}\n}}\n");
        Ok(())
    }

    /// Append the handling of an event with `mapping`, named `name`, to `out`, indented
    /// by `indent`: its value (from `event`, an HTML event, if `html`, and otherwise
    /// from `value`, a reported value), recorded and sent to the application through
    /// `element`, the variable of the element.  `guard` is the condition, followed by
    /// `&&`, that the event is reported on, if any.
    #[allow(clippy::too_many_arguments)]
    fn input(
        &self,
        out: &mut String,
        indent: &str,
        element: &str,
        name: &str,
        mapping: &EventMapping,
        html: bool,
        guard: &str,
        computed: Option<&str>,
    ) -> Result<(), MappingError> {
        if mapping.send_event.is_none() && mapping.send_value.is_none() {
            return Err(self.error(&format!("reports `{name}` as nothing")));
        }
        if let Some(local) = computed {
            if mapping.value.is_some() {
                return Err(self.error(&format!(
                    "reports `{name}` with both a `value` and a `computed` value"
                )));
            }
            // The value computed when the element was rendered, for each event.
            let _ = writeln!(out, "{indent}let value = {local}.clone();");
            if mapping.send_unchecked.is_some() {
                let _ = writeln!(out, "{indent}let checked = retrace_dioxus::truthy(&value);");
            }
            return self.send(out, indent, element, mapping, guard);
        }
        if mapping.value.is_none() && (mapping.send_value.is_some() || mapping.set_prop.is_some()) {
            return Err(self.error(&format!(
                "sends or records the value of `{name}` without saying what it is"
            )));
        }
        if mapping.send_unchecked.is_some()
            && !matches!(mapping.value, Some(EventValue::Bool | EventValue::Checked))
        {
            return Err(self.error(&format!(
                "sends an input when `{name}` is false, but its value isn't a Boolean"
            )));
        }
        let read = match (mapping.value, html) {
            (None, _) => "",
            (Some(EventValue::Bool), true) => "let checked = event.checked();\n",
            (Some(EventValue::Text), true) => {
                "let value = retrace_core::PropValue::from(event.value());\n"
            }
            (Some(EventValue::Checked), true) => "let checked = true;\n",
            (Some(EventValue::Checked), false) => {
                return Err(self.error(&format!(
                    "reports `{name}` with the value `checked`, which is for HTML events"
                )));
            }
            (Some(EventValue::Number), true) => {
                "let Ok(number) = event.value().trim().parse::<f64>() else {\n    return;\n};\n"
            }
            (Some(EventValue::Bool), false) => {
                "let Some(checked) = value.as_bool() else {\n    return;\n};\n"
            }
            (Some(EventValue::Text), false) => {
                "let Some(text) = value.as_str() else {\n    return;\n};\n\
                 let value = retrace_core::PropValue::from(text);\n"
            }
            (Some(EventValue::Number), false) => {
                "let number = value\n    .as_number()\n    .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));\n\
                 let Some(number) = number else {\n    return;\n};\n"
            }
        };
        for line in read.lines() {
            let _ = writeln!(out, "{indent}{line}");
        }
        match mapping.value {
            Some(EventValue::Bool | EventValue::Checked) => {
                let _ = writeln!(
                    out,
                    "{indent}let value = retrace_core::PropValue::from(checked);"
                );
            }
            Some(EventValue::Number) => {
                let _ = writeln!(
                    out,
                    "{indent}let value = retrace_core::PropValue::from(number);"
                );
            }
            _ => {}
        }
        self.send(out, indent, element, mapping, guard)
    }

    /// The end of [`input`](Self::input): record the event's `value`, in a variable of
    /// that name, if it sets a property, and send the input it sends, if the application
    /// listens for it, with the value, or picked by whether it is `checked`.
    fn send(
        &self,
        out: &mut String,
        indent: &str,
        element: &str,
        mapping: &EventMapping,
        guard: &str,
    ) -> Result<(), MappingError> {
        if let Some(prop) = &mapping.set_prop {
            let _ = writeln!(
                out,
                "{indent}{element}.set_user_prop({}, &value);",
                self.prop(prop)
            );
        }
        let stop = if mapping.stop {
            format!("{indent}    event.stop_propagation();\n")
        } else {
            String::new()
        };
        if let Some(event) = &mapping.send_event {
            let input = match &mapping.send_unchecked {
                Some(unchecked) => {
                    let _ = writeln!(
                        out,
                        "{indent}let input = if checked {{ {} }} else {{ {} }};",
                        standard(INPUTS, event),
                        standard(INPUTS, unchecked)
                    );
                    "input".to_owned()
                }
                None => standard(INPUTS, event),
            };
            let _ = write!(
                out,
                "{indent}if {guard}{element}.listens_for({input}) {{\n{stop}\
                 {indent}    {element}.send_event({input});\n{indent}}}\n"
            );
        }
        if let Some(input) = &mapping.send_value {
            let input = standard(INPUTS, input);
            let _ = write!(
                out,
                "{indent}if {guard}{element}.listens_for({input}) {{\n{stop}\
                 {indent}    {element}.send_value({input}, &value);\n{indent}}}\n"
            );
        }
        Ok(())
    }

    /// Append the `rsx!` of `node` to `out`, indented by `indent`.
    fn node(
        &mut self,
        out: &mut String,
        node: &'a TagNode,
        indent: &str,
    ) -> Result<(), MappingError> {
        let (indent, inner) = match &node.when {
            Some(condition) => {
                let condition = self.test(condition)?;
                let _ = writeln!(out, "{indent}if {condition} {{");
                (format!("{indent}    "), true)
            }
            None => (indent.to_owned(), false),
        };
        let attributes = format!("{indent}    ");
        let _ = writeln!(out, "{indent}{} {{", node.tag);
        for (name, value) in &node.attributes {
            // A literal string, the ID, and a Boolean are passed on as they are, and
            // anything else through a value.  A literal string is a format string to
            // `rsx!`, so its braces are escaped.
            let id = ValueExpression::List(vec![ValueExpression::Text("id".to_owned())]);
            let expression = match value {
                ValueExpression::Text(text) => {
                    format!("{:?}", text.replace('{', "{{").replace('}', "}}"))
                }
                _ if *value == id => "\"{element.id()}\"".to_owned(),
                _ => match self.compile(value)? {
                    Compiled::Bool(test) => test,
                    Compiled::Value(value) => format!("retrace_dioxus::attribute({value})"),
                },
            };
            let _ = writeln!(out, "{attributes}{name:?}: {expression},");
        }
        for (event, mapping) in &node.events {
            let Some((_, kind)) = EVENTS.iter().find(|(name, _)| *name == event) else {
                return Err(self.error(&format!("reports the unknown event `{event}`")));
            };
            // `checked` doesn't read the event, so any event can have it.
            let reads_value = mapping
                .value
                .is_some_and(|value| value != EventValue::Checked);
            if reads_value && *kind != "FormEvent" {
                return Err(self.error(&format!(
                    "reads the value of `{event}`, but it isn't a form event"
                )));
            }
            // The element that the handler reports for, named for the event, and
            // numbered when more than one of the widget's HTML elements reports it, as
            // each of a pagination's page links reports its click.
            let base = format!("on_{}", event.replace('-', "_"));
            let mut variable = base.clone();
            let mut number = 1;
            while self.handlers.contains(&variable) {
                number += 1;
                variable = format!("{base}_{number}");
            }
            let guard = match &mapping.when {
                Some(condition) => {
                    let condition = self.test(condition)?;
                    let local = format!("{variable}_when");
                    self.locals.push((local.clone(), condition));
                    format!("{local} && ")
                }
                None => String::new(),
            };
            // The event is read for its value, unless that is always `true`.
            let reads = mapping
                .value
                .is_some_and(|value| value != EventValue::Checked);
            if mapping.key.is_some() && *kind != "KeyboardEvent" {
                return Err(self.error(&format!(
                    "reports `{event}` for a key, but it isn't a keyboard event"
                )));
            }
            let uses_event = mapping.stop || mapping.prevent || mapping.key.is_some() || reads;
            let parameter = if uses_event { "event" } else { "_" };
            let _ = writeln!(out, "{attributes}on{event}: move |{parameter}: {kind}| {{");
            if let Some(keys) = &mapping.key {
                let keys = keys.keys();
                if keys.is_empty() {
                    return Err(self.error(&format!("reports `{event}` for no keys")));
                }
                let pattern = keys
                    .iter()
                    .map(|key| format!("{key:?}"))
                    .collect::<Vec<_>>()
                    .join(" | ");
                let _ = writeln!(
                    out,
                    "{attributes}    if !matches!(event.key().to_string().as_str(), {pattern}) {{\n\
                     {attributes}        return;\n{attributes}    }}"
                );
            }
            if mapping.prevent {
                let _ = writeln!(out, "{attributes}    event.prevent_default();");
            }
            let computed = match &mapping.computed {
                Some(value) => {
                    let value = self.expression(value)?;
                    let local = format!("{variable}_value");
                    self.locals.push((
                        local.clone(),
                        format!("retrace_core::PropValue::clone_static(&{value})"),
                    ));
                    Some(local)
                }
                None => None,
            };
            self.input(
                out,
                &format!("{attributes}    "),
                &variable,
                event,
                mapping,
                true,
                &guard,
                computed.as_deref(),
            )?;
            let _ = writeln!(out, "{attributes}}},");
            self.handlers.push(variable);
        }
        for child in &node.content {
            match child {
                Node::Tag(tag) => self.node(out, tag, &attributes)?,
                Node::Slot(slot) => {
                    let _ = writeln!(
                        out,
                        "{attributes}{{element.slot({}).render()}}",
                        self.slot(&slot.slot)
                    );
                }
                Node::Text(text) => {
                    let value = self.expression(&text.text)?;
                    let _ = writeln!(
                        out,
                        "{attributes}{{retrace_dioxus::text_of(&{value}).unwrap_or_default()}}"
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
        assert_eq!(constant_case("stringFormatter"), "STRING_FORMATTER");
        assert_eq!(constant_case("neutral-xs"), "NEUTRAL_XS");
        assert_eq!(constant_case("page"), "PAGE");
    }

    #[test]
    fn standard_names_are_their_constants() {
        assert_eq!(standard(SLOTS, "label"), "retrace_core::SLOT_LABEL");
        assert_eq!(standard(INPUTS, "f+"), "retrace_core::INPUT_FOCUS");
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
        assert!(generate_widgets_module(&["box"]).is_err());
    }

    #[test]
    fn literals_are_as_they_are_and_style_dimensions_are_their_values() {
        let yaml = "iface: container\nmodule_doc: X.\ndoc: X.\nprefix: X\n\
                    style_prefix: x\nstyle_dimensions:\n  SIZES: [s, m-l]\nroot:\n  tag: div\n\
                    \x20 attributes:\n    style: \"a {b} c\"\n\
                    \x20   size: [concat, \"size-\", [dimension, SIZES]]\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        // A literal string's braces are escaped for `rsx!`.
        assert!(source.contains("\"style\": \"a {{b}} c\","), "{source}");
        assert!(
            source.contains(
                "\"size\": retrace_dioxus::attribute(retrace_dioxus::concat(&[\
                 retrace_core::PropValue::from(\"size-\"), retrace_core::PropValue::from(sizes)])),"
            ),
            "{source}"
        );
        // Each style's values are found by the whole style, so that a value can have a
        // `-` in it.
        assert!(
            source.contains(
                "    let sizes = match style {\n        \"x-s\" => \"s\",\n        \
                 \"x-m-l\" => \"m-l\",\n        _ => \"\",\n    };"
            ),
            "{source}"
        );
    }

    #[test]
    fn mapped_dimension_values_and_property_text_are_rendered() {
        let yaml = "iface: display\nmodule_doc: X.\ndoc: X.\nprefix: X\n\
                    style_dimensions:\n  SIDES:\n    h: horizontal\n    v: vertical\n\
                    props:\n  PROP_TEXT:\n    name: text\nroot:\n  tag: div\n\
                    \x20 attributes:\n    side: [dimension, SIDES]\n\
                    \x20 content:\n    - text: [prop, PROP_TEXT]\n";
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
            source.contains(
                "{retrace_dioxus::text_of(&element.prop(X_PROP_TEXT)).unwrap_or_default()}"
            ),
            "{source}"
        );
        let unknown = yaml.replace("[dimension, SIDES]", "[dimension, OTHER]");
        assert!(generate_widget(&unknown, "x", "install").is_err());
    }

    /// The source of a `div` whose attribute `a` is `expression`, in a widget with a
    /// property `PROP_P`, and the `enabled` property.
    fn attribute_source(expression: &str) -> Result<String, MappingError> {
        let yaml = format!(
            "iface: display\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
             props:\n  PROP_P:\n    name: p\nenable_prop: enabled\n\
             root:\n  tag: div\n  attributes:\n    a: {expression}\n"
        );
        generate_widget(&yaml, "x", "install")
    }

    #[test]
    fn expressions_compute_values_and_booleans() {
        let cases = [
            ("true", "\"a\": true,"),
            ("[id]", "\"a\": \"{element.id()}\","),
            ("[not, [enabled]]", "\"a\": !enabled,"),
            (
                "[and, [has, label], [enabled]]",
                "\"a\": !element.slot(retrace_core::SLOT_LABEL).is_empty() && enabled,",
            ),
            (
                "[or, [has, label], [not, [enabled]]]",
                "\"a\": !element.slot(retrace_core::SLOT_LABEL).is_empty() || !enabled,",
            ),
            (
                "[bool, [prop, PROP_P]]",
                "\"a\": retrace_dioxus::truthy(&element.prop(X_PROP_P)),",
            ),
            (
                "[flag, [prop, value]]",
                "\"a\": retrace_dioxus::attribute(if retrace_dioxus::truthy(&element.prop(\
                 retrace_core::PROP_VALUE)) { retrace_core::PropValue::from(\"\") } else { \
                 retrace_core::PropValue::Null }),",
            ),
            (
                "[\"...\", x, [slot, description]]",
                "\"a\": retrace_dioxus::attribute(retrace_dioxus::join_words(&[\
                 retrace_core::PropValue::from(\"x\"), retrace_dioxus::slot_value(&element, \
                 retrace_core::SLOT_DESCRIPTION)])),",
            ),
            (
                "[match, [prop, PROP_P], a, 1, b]",
                "\"a\": retrace_dioxus::attribute(match retrace_dioxus::text_of(&element.prop(\
                 X_PROP_P)).as_deref() { Some(\"a\") => retrace_core::PropValue::from(1.0_f64), _ => \
                 retrace_core::PropValue::from(\"b\") }),",
            ),
            (
                "[add, [prop, PROP_P], 1]",
                "\"a\": retrace_dioxus::attribute(retrace_dioxus::sum(&[element.prop(X_PROP_P), \
                 retrace_core::PropValue::from(1.0_f64)])),",
            ),
            (
                "[if, [eq, [prop, PROP_P], 2], yes]",
                "\"a\": retrace_dioxus::attribute(if retrace_dioxus::text_of(&element.prop(\
                 X_PROP_P)) == retrace_dioxus::text_of(&retrace_core::PropValue::from(2.0_f64)) { \
                 retrace_core::PropValue::from(\"yes\") } else { retrace_core::PropValue::Null }),",
            ),
        ];
        for (expression, line) in cases {
            let source = attribute_source(expression).unwrap();
            assert!(source.contains(line), "{expression}: {line}\n{source}");
        }
        for wrong in [
            "[frobnicate, x]",
            "[not]",
            "[prop, a, b]",
            "[1, 2]",
            "[match, x, [y], z]",
            "[add]",
        ] {
            assert!(attribute_source(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_widget_provides_values_that_the_widgets_in_it_read() {
        let yaml = "iface: selection+\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
                    provides:\n  group: [concat, g, [id]]\n\
                    root:\n  tag: div\n  attributes:\n    name: [context, group]\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        for line in [
            "retrace_dioxus::provide_values(&[(\"group\", retrace_dioxus::concat(&[\
             retrace_core::PropValue::from(\"g\"), retrace_core::PropValue::from(f64::from(element.id()))\
             ]))]);",
            "\"name\": retrace_dioxus::attribute(retrace_dioxus::context_value(\"group\")),",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
    }

    #[test]
    fn a_form_event_reads_its_value() {
        let yaml = "iface: string\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
                    root:\n  tag: input\n  events:\n    input:\n      value: number\n\
                    \x20     send_value: \"=\"\n      set_prop: value\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        for line in [
            "oninput: move |event: FormEvent| {",
            "let Ok(number) = event.value().trim().parse::<f64>() else {",
            "on_input.set_user_prop(retrace_core::PROP_VALUE, &value);",
            "on_input.send_value(retrace_core::INPUT_VALUE, &value);",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
        // Only a form event has a value.
        let click = yaml.replace("    input:", "    click:");
        assert!(generate_widget(&click, "x", "install").is_err());
        // But any event can be `checked`, which is always true.
        let checked = click.replace("value: number", "value: checked");
        let source = generate_widget(&checked, "x", "install").unwrap();
        for line in [
            "onclick: move |_: MouseEvent| {",
            "let checked = true;",
            "on_click.send_value(retrace_core::INPUT_VALUE, &value);",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
    }

    #[test]
    fn an_event_can_be_for_a_key_and_prevent_its_default_action() {
        let yaml = "iface: button\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
                    root:\n  tag: a\n  events:\n    keydown:\n      key: \" \"\n\
                    \x20     prevent: true\n      send_event: c\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        for line in [
            "onkeydown: move |event: KeyboardEvent| {",
            "if !matches!(event.key().to_string().as_str(), \" \") {",
            "event.prevent_default();",
            "on_keydown.send_event(retrace_core::INPUT_CLICK);",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
        // Only a keyboard event is for a key.
        let click = yaml.replace("keydown", "click");
        assert!(generate_widget(&click, "x", "install").is_err());
        // An event can be for any of a list of keys.
        let either = yaml.replace("key: \" \"", "key: [\" \", Enter]");
        let source = generate_widget(&either, "x", "install").unwrap();
        assert!(
            source.contains("if !matches!(event.key().to_string().as_str(), \" \" | \"Enter\") {"),
            "{source}"
        );
    }

    #[test]
    fn an_event_can_have_a_value_computed_when_rendered() {
        let yaml = "iface: expander\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
                    props:\n  PROP_EXPANDED:\n    name: expanded\n\
                    root:\n  tag: a\n  events:\n    click:\n\
                    \x20     computed: [not, [prop, PROP_EXPANDED]]\n\
                    \x20     send_event: \"+\"\n      send_unchecked: \"-\"\n\
                    \x20     set_prop: PROP_EXPANDED\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        for line in [
            "let on_click_value = retrace_core::PropValue::clone_static(&",
            "let value = on_click_value.clone();",
            "let checked = retrace_dioxus::truthy(&value);",
            "on_click.set_user_prop(X_PROP_EXPANDED, &value);",
            "let input = if checked { retrace_core::INPUT_EXPAND } else { retrace_core::INPUT_COLLAPSE };",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
        // An event has one value or the other.
        let both = yaml.replace("      computed:", "      value: bool\n      computed:");
        assert!(generate_widget(&both, "x", "install").is_err());
    }

    #[test]
    fn numbers_are_compared() {
        let source = attribute_source("[if, [lt, [prop, PROP_P], 3], small]").unwrap();
        assert!(
            source.contains(
                "if retrace_dioxus::less_than(&element.prop(X_PROP_P), &\
                 retrace_core::PropValue::from(3.0_f64)) {"
            ),
            "{source}"
        );
    }

    #[test]
    fn a_report_records_its_property_and_picks_its_input() {
        let yaml = "iface: expander+\nmodule_doc: X.\ndoc: X.\nprefix: X\nstyles: [x]\n\
                    props:\n  PROP_EXPANDED:\n    name: expanded\n\
                    reports:\n  expanded:\n    value: bool\n    send_event: \"+\"\n\
                    \x20   send_unchecked: \"-\"\n    set_prop: PROP_EXPANDED\n\
                    root:\n  tag: div\n  attributes:\n    data-retrace-id: [id]\n";
        let source = generate_widget(yaml, "x", "install").unwrap();
        // A group interface's styles, and a standard property's constant.
        assert!(
            source.contains("pub const EXPANDER_GROUP_STYLE_X: &str = \"x\";"),
            "{source}"
        );
        assert!(
            source.contains("pub const X_PROP_EXPANDED: &str = retrace_core::PROP_EXPANDED;"),
            "{source}"
        );
        for line in [
            "element.on_dom_event(\"expanded\", |element, value| {",
            "let Some(checked) = value.as_bool() else {",
            "element.set_user_prop(X_PROP_EXPANDED, &value);",
            "let input = if checked { retrace_core::INPUT_EXPAND } else { retrace_core::INPUT_COLLAPSE };",
            "if element.listens_for(input) {",
            "element.send_event(input);",
        ] {
            assert!(source.contains(line), "{line}\n{source}");
        }
        // Only a Boolean has an input for false.
        let text = yaml.replace("value: bool", "value: text");
        assert!(generate_widget(&text, "x", "install").is_err());
        // The channel finds the element by its ID, which an HTML element must have.
        let anonymous = yaml.replace("  attributes:\n    data-retrace-id: [id]\n", "");
        assert!(generate_widget(&anonymous, "x", "install").is_err());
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
