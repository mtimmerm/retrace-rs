//! The default number formatters: a number as an integer, a decimal, a percentage, or
//! a gauge.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace_core::{
    ElementId, ErrorReporter, IFACE_NUMBER_FORMATTER, PROP_MAX_VALUE, PROP_MIN_VALUE, PROP_VALUE,
};

use super::number_input::PROP_PRECISION;
use super::spacing::{inner_area, outer_height, outer_width};
use super::text::{render_line, width_of};
use super::theme::Theme;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, TerminalMetrics,
};

/// The look of a [`NumberFormatter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberFormatterVariant {
    /// Rounded to a whole number, with thousands separated by commas.
    Integer,
    /// With a fixed number of decimal places: the `precision` property, or two.
    Decimal,
    /// As a percentage of one, with a `%` sign: the `precision` property's places, or
    /// none.
    Percent,
    /// A bar filled in proportion to where the value is between the `minValue` and
    /// `maxValue` properties (zero and one unless set), with the percentage after it.
    Gauge,
}

impl NumberFormatterVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "integer" => Self::Integer,
            "decimal" => Self::Decimal,
            "percent" => Self::Percent,
            "gauge" => Self::Gauge,
            _ => return None,
        })
    }
}

/// A number formatter: its [`value`](PROP_VALUE) property shown as the
/// [`NumberFormatterVariant`] says, on one line.  No value (null or NaN) shows nothing.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct NumberFormatter {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: NumberFormatterVariant,
}

impl NumberFormatter {
    /// Create the formatter for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: NumberFormatterVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
        })
    }

    fn number_prop(&self, name: &str) -> Option<f64> {
        self.base.prop(name).as_number().filter(|n| n.is_finite())
    }

    fn precision(&self, default: usize) -> usize {
        self.number_prop(PROP_PRECISION)
            .map_or(default, |p| p.max(0.0).round() as usize)
    }

    /// Where the value is between the minimum and the maximum, from zero to one.
    fn ratio(&self) -> Option<f64> {
        let value = self.number_prop(PROP_VALUE)?;
        let min = self.number_prop(PROP_MIN_VALUE).unwrap_or(0.0);
        let max = self.number_prop(PROP_MAX_VALUE).unwrap_or(1.0);
        if max <= min {
            return None;
        }
        Some(((value - min) / (max - min)).clamp(0.0, 1.0))
    }

    /// The text shown (after the bar, for a gauge).
    fn text(&self) -> String {
        match self.variant {
            NumberFormatterVariant::Integer => self
                .number_prop(PROP_VALUE)
                .map_or(String::new(), |n| with_separators(n.round() as i64)),
            NumberFormatterVariant::Decimal => self
                .number_prop(PROP_VALUE)
                .map_or(String::new(), |n| format!("{:.*}", self.precision(2), n)),
            NumberFormatterVariant::Percent => {
                self.number_prop(PROP_VALUE).map_or(String::new(), |n| {
                    format!("{:.*}%", self.precision(0), n * 100.0)
                })
            }
            NumberFormatterVariant::Gauge => self.ratio().map_or(String::new(), |r| {
                format!("{:.*}%", self.precision(0), r * 100.0)
            }),
        }
    }
}

/// `n` with its thousands separated by commas.
fn with_separators(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

impl ElementWidgetImpl for NumberFormatter {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let text = width_of(&self.text());
            let content = match self.variant {
                NumberFormatterVariant::Gauge => {
                    SizeConstraint::new(10 + 1 + text.max(4), u16::MAX, 1.0)
                }
                _ => SizeConstraint::fixed(text),
            };
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base
            .layout_height(width, || outer_height(&self.base, SizeConstraint::fixed(1)))
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = inner_area(&self.base, area);
        if area.is_empty() {
            return;
        }
        let theme = &self.theme;
        let text = self.text();
        match self.variant {
            NumberFormatterVariant::Gauge => {
                let label_w = width_of(&text).max(4);
                let bar_w = area.width.saturating_sub(label_w + 1);
                let filled = self
                    .ratio()
                    .map_or(0, |r| (r * f64::from(bar_w)).round() as u16);
                for x in 0..bar_w {
                    let (symbol, style) = if x < filled {
                        (theme.symbols.filled, theme.accent)
                    } else {
                        (theme.symbols.track, theme.border)
                    };
                    buf.set_stringn(area.x + x, area.y, symbol, 1, style);
                }
                let label = Rect::new(
                    area.x + bar_w + 1.min(area.width - bar_w),
                    area.y,
                    label_w.min(area.width.saturating_sub(bar_w + 1)),
                    1,
                );
                render_line(&text, label, buf, theme.text);
            }
            _ => render_line(&text, area, buf, theme.text),
        }
    }
}

/// Register the number formatter styles: `integer`, `decimal`, `percent`, and
/// `gauge`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("integer", NumberFormatterVariant::Integer),
        ("decimal", NumberFormatterVariant::Decimal),
        ("percent", NumberFormatterVariant::Percent),
        ("gauge", NumberFormatterVariant::Gauge),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_NUMBER_FORMATTER,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                NumberFormatter::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::with_separators;

    #[test]
    fn thousands_are_separated() {
        assert_eq!(with_separators(0), "0");
        assert_eq!(with_separators(999), "999");
        assert_eq!(with_separators(1000), "1,000");
        assert_eq!(with_separators(-1234567), "-1,234,567");
    }
}
