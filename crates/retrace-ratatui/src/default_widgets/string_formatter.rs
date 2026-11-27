//! The default string formatters: a string shown as text, a heading, dimmed, or as
//! code.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace_core::{ElementId, ErrorReporter, IFACE_STRING_FORMATTER, PROP_VALUE, PropValue};

use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::text::{render_wrapped, wrapped_height, wrapped_width};
use super::theme::Theme;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, TerminalMetrics,
};

/// The look of a [`StringFormatter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StringFormatterVariant {
    /// Ordinary text.
    Text,
    /// A heading.
    Heading,
    /// Secondary text.
    Dim,
    /// Code or another literal.
    Code,
}

impl StringFormatterVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "text" => Self::Text,
            "heading" => Self::Heading,
            "dim" => Self::Dim,
            "code" => Self::Code,
            _ => return None,
        })
    }
}

/// A string formatter: its [`value`](PROP_VALUE) property as wrapped text, in the
/// style the [`StringFormatterVariant`] says.  A number or Boolean value is shown as text too.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct StringFormatter {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: StringFormatterVariant,
}

impl StringFormatter {
    /// Create the formatter for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: StringFormatterVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
        })
    }

    /// The text shown.
    fn text(&self) -> String {
        match self.base.prop(PROP_VALUE) {
            PropValue::Null => String::new(),
            PropValue::Bool(b) => b.to_string(),
            PropValue::Number(n) => n.to_string(),
            PropValue::Coords((x, y)) => format!("({x}, {y})"),
            value => value.as_str().unwrap_or("").to_owned(),
        }
    }
}

impl ElementWidgetImpl for StringFormatter {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        self.base
            .layout_width(|| outer_width(&self.base, wrapped_width(&self.text())))
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let rows = wrapped_height(&self.text(), inner_width(&self.base, width));
            outer_height(&self.base, SizeConstraint::fixed(rows))
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let style = match self.variant {
            StringFormatterVariant::Text => self.theme.text,
            StringFormatterVariant::Heading => self.theme.heading,
            StringFormatterVariant::Dim => self.theme.dim,
            StringFormatterVariant::Code => self.theme.code,
        };
        render_wrapped(&self.text(), inner_area(&self.base, area), buf, style);
    }
}

/// Register the string formatter styles: `text`, `heading`, `dim`, and `code`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("text", StringFormatterVariant::Text),
        ("heading", StringFormatterVariant::Heading),
        ("dim", StringFormatterVariant::Dim),
        ("code", StringFormatterVariant::Code),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_STRING_FORMATTER,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                StringFormatter::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
