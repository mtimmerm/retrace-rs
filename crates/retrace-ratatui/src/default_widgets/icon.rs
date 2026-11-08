//! The default icons: a single-cell glyph for each of a set of names.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace::flex::ErrorReporter;
use retrace::protocol::ElementId;
use retrace::standard_elements::IFACE_ICON;

use super::spacing::{inner_area, outer_height, outer_width};
use super::theme::Theme;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, TerminalMetrics,
};

/// The icons that are registered, by name, with the glyph each is drawn as.  The name
/// is the icon element's style.
pub const ICONS: &[(&str, &str)] = &[
    ("check", "✓"),
    ("cross", "✗"),
    ("plus", "+"),
    ("minus", "−"),
    ("warning", "⚠"),
    ("info", "ℹ"),
    ("star", "★"),
    ("heart", "♥"),
    ("gear", "⚙"),
    ("up", "↑"),
    ("down", "↓"),
    ("left", "←"),
    ("right", "→"),
    ("dot", "•"),
    ("circle", "○"),
    ("square", "■"),
    ("flag", "⚑"),
    ("pencil", "✎"),
    ("home", "⌂"),
    ("search", "⌕"),
];

/// An icon: one cell showing a glyph, in the accent style.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct Icon {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    glyph: &'static str,
}

impl Icon {
    /// Create the icon for element `id`, drawn as `glyph`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        glyph: &'static str,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            glyph,
        })
    }
}

impl ElementWidgetImpl for Icon {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        outer_width(&self.base, SizeConstraint::fixed(1))
    }

    fn layout_height(&self, _width: u16) -> SizeConstraint {
        outer_height(&self.base, SizeConstraint::fixed(1))
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        let area = inner_area(&self.base, area);
        if area.is_empty() {
            return;
        }
        buf.set_stringn(area.x, area.y, self.glyph, 1, self.theme.accent);
    }
}

/// Register an icon for each name in [`ICONS`].
pub fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (name, glyph) in ICONS {
        let theme = theme.clone();
        host.register(
            IFACE_ICON,
            name,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                Icon::new(id, iface, style, errors, theme.clone(), glyph) as Arc<dyn ElementWidget>
            },
        );
    }
}
