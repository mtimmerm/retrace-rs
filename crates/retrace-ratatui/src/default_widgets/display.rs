//! The default display-only elements: rules and a spacer.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace::flex::ErrorReporter;
use retrace::protocol::ElementId;
use retrace::standard_elements::IFACE_DISPLAY;

use super::spacing::{inner_area, outer_height, outer_width};
use super::theme::Theme;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, TerminalMetrics,
};

/// What a [`Display`] shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayVariant {
    /// A horizontal rule across the width it is given, one row tall.
    Rule,
    /// A vertical rule down the height it is given, one column wide.
    VRule,
    /// Nothing: it takes whatever space it is given, to push its siblings apart.
    Spacer,
}

impl DisplayVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "rule" => Self::Rule,
            "vrule" => Self::VRule,
            "spacer" => Self::Spacer,
            _ => return None,
        })
    }
}

/// A display-only element with no content of its own: a rule or a spacer, as the
/// [`DisplayVariant`] says.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct Display {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: DisplayVariant,
}

impl Display {
    /// Create the element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: DisplayVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
        })
    }
}

impl ElementWidgetImpl for Display {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        let content = match self.variant {
            DisplayVariant::Rule | DisplayVariant::Spacer => SizeConstraint::new(1, u16::MAX, 1.0),
            DisplayVariant::VRule => SizeConstraint::fixed(1),
        };
        outer_width(&self.base, content)
    }

    fn layout_height(&self, _width: u16) -> SizeConstraint {
        let content = match self.variant {
            DisplayVariant::VRule | DisplayVariant::Spacer => SizeConstraint::new(1, u16::MAX, 1.0),
            DisplayVariant::Rule => SizeConstraint::fixed(1),
        };
        outer_height(&self.base, content)
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let area = inner_area(&self.base, area);
        if area.is_empty() {
            return;
        }
        let symbols = &self.theme.symbols;
        match self.variant {
            DisplayVariant::Rule => {
                for x in area.left()..area.right() {
                    buf.set_stringn(x, area.y, symbols.rule, 1, self.theme.border);
                }
            }
            DisplayVariant::VRule => {
                for y in area.top()..area.bottom() {
                    buf.set_stringn(area.x, y, symbols.vrule, 1, self.theme.border);
                }
            }
            DisplayVariant::Spacer => {}
        }
    }
}

/// Register the display styles: `rule`, `vrule`, and `spacer`.
pub fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("rule", DisplayVariant::Rule),
        ("vrule", DisplayVariant::VRule),
        ("spacer", DisplayVariant::Spacer),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_DISPLAY,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                Display::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
