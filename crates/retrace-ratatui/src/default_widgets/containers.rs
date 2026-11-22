//! The default bordered containers: a box sized to its content, and a panel that fills
//! the space it is given.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use ratatui::text::Span;
use ratatui::widgets::{Block, Widget};
use retrace::{ElementId, ErrorReporter, IFACE_CONTAINER, SLOT_MAIN, SLOT_TITLE};

use super::spacing::{inner_width, outer_height, outer_width};
use super::text::slot_text;
use super::theme::Theme;
use crate::constraints::{SizeConstraint, covering, item_height, item_width, sum};
use crate::container::Children;
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    CHANGE_FOCUS, ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate,
    FocusEvent, SlotItem, TerminalMetrics, WidgetEvent, rect_center,
};

/// The look of a [`BoxContainer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxVariant {
    /// A plain border, sized to the content.
    Box,
    /// A rounded border, grown to fill the space it is given.
    Panel,
}

impl BoxVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "box" => Self::Box,
            "panel" => Self::Panel,
            _ => return None,
        })
    }
}

/// A bordered container: the children in its main slot laid out as a column inside a
/// border, with the text of its [`title`](SLOT_TITLE) slot in the top edge.  The
/// column takes the `gap`, `justify`, and `align` properties like a
/// [`ColElement`](crate::standard_containers::ColElement); the `width` and `height`
/// properties include the border and any padding.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct BoxContainer {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: BoxVariant,
    children: Children,
    constraints: Mutex<ItemConstraints>,
}

impl BoxContainer {
    /// Create the container for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: BoxVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            children: Children::new(),
            constraints: Mutex::default(),
        })
    }

    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    fn layout_options(&self) -> LinearLayoutOptions {
        LinearLayoutOptions {
            direction: Direction::Vertical,
            gap: self.base.get_gap_prop().unwrap_or(0),
            justify: self.base.get_justify_prop().unwrap_or_default(),
            align: self.base.get_align_prop().unwrap_or_default(),
        }
    }

    /// The content constraint as the variant wants it: a panel grows without limit.
    fn sized(&self, content: SizeConstraint) -> SizeConstraint {
        match self.variant {
            BoxVariant::Box => content,
            BoxVariant::Panel => SizeConstraint::new(content.min, u16::MAX, content.grow.max(1.0)),
        }
    }

    fn block(&self) -> Block<'static> {
        let symbols = match self.variant {
            BoxVariant::Box => self.theme.symbols.border,
            BoxVariant::Panel => self.theme.symbols.panel_border,
        };
        let mut block = Block::bordered()
            .border_set(symbols)
            .border_style(self.theme.border);
        let title = slot_text(&self.base, SLOT_TITLE);
        if !title.is_empty() {
            block = block.title(Span::styled(format!(" {title} "), self.theme.heading));
        }
        block
    }

    /// The area the children are laid out in when the element is rendered into `area`.
    fn content_area(&self, area: Rect) -> Rect {
        self.base
            .padding()
            .inset(Block::bordered().inner(self.base.margins().inset(area)))
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }
}

impl ElementWidgetImpl for BoxContainer {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    /// A child that takes the focus becomes the focused child.
    fn child_layout_changed(
        &self,
        child: &Arc<dyn ElementWidget>,
        change: &'static str,
    ) -> Option<&'static str> {
        if change == CHANGE_FOCUS {
            self.children.focus_taken(child);
        }
        self.base.child_changed(change)
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        self.children.retain(&child_elements(&self.items()));
        changed
    }

    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let widths: Vec<SizeConstraint> = self
                .items()
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            let title = slot_text(&self.base, SLOT_TITLE);
            let title_width = if title.is_empty() {
                0
            } else {
                super::text::width_of(&title) + 2
            };
            let content = covering(&[covering(&widths), SizeConstraint::fixed(title_width)]);
            self.constraints.lock().widths = widths;
            outer_width(&self.base, self.sized(content).with_margin(1, 1))
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let inner = inner_width(&self.base, width).saturating_sub(2);
            let options = self.layout_options();
            let mut constraints = self.constraints.lock();
            let widths = options.extents_across(inner, &constraints.widths);
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let gaps = options.gaps_between(heights.len());
            let content = sum(&heights).with_margin(0, gaps);
            constraints.heights = heights;
            outer_height(&self.base, self.sized(content).with_margin(1, 1))
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = self.base.margins().inset(area);
        if area.is_empty() {
            return;
        }
        self.block().render(area, buf);
        let content = self.content_area(area);
        let constraints = self.constraints.lock().clone();
        let rendered = render_linear(
            &self.items(),
            &constraints,
            self.layout_options(),
            content,
            buf,
        );
        self.children.rendered(content, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(self.content_area(area))
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.children.focus_cursor(self.content_area(area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let changed = self.children.route_key(event);
        self.after_routing(changed)
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let changed = self.children.route_mouse(event);
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let changed = self.children.route_focus(
            &child_elements(&self.items()),
            Some(Direction::Vertical),
            event,
        );
        self.after_routing(changed)
    }
}

/// Register the bordered container styles: `box` and `panel`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [("box", BoxVariant::Box), ("panel", BoxVariant::Panel)] {
        let theme = theme.clone();
        host.register(
            IFACE_CONTAINER,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                BoxContainer::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
