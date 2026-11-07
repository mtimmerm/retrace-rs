//! The standard containers: elements that lay the children in their main slot out, and
//! route input to them.
//!
//! - [`RowElement`] arranges its children horizontally.  Each is rendered at the row's
//!   full height, with its width determined by
//!   [`allocate_space`].
//! - [`ColElement`] does the same vertically: each child is rendered at the column's
//!   full width, with its height determined by `allocate_space`.
//! - [`StackElement`] renders all of its children in the same place, in order, so that
//!   the last child renders on top of the others.
//!
//! All three are built on [`Children`] for input routing, and determine what they need
//! to render during the two layout passes (see the
//! [widget module docs](crate::widget#layout)).

use std::marker::PhantomData;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Paragraph, Widget};
use retrace::flex::ErrorReporter;
use retrace::protocol::{ElementId, SLOT_MAIN};

use crate::constraints::{
    SizeConstraint, allocate_space, covering, item_height, item_width, sum, wrap_text,
};
use crate::container::Children;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    SlotItem, TerminalMetrics, WidgetEvent, rect_center,
};

//=============================================================================
// Items
//=============================================================================

/// Render `item` into `area`; text is wrapped to the area's width.
fn render_item(item: &SlotItem, area: Rect, buf: &mut Buffer) {
    match item {
        SlotItem::Element(element) => element.render(area, buf),
        SlotItem::Text(text) => {
            let lines: Vec<Line> = wrap_text(text, area.width)
                .into_iter()
                .map(Line::from)
                .collect();
            Paragraph::new(Text::from(lines)).render(area, buf);
        }
    }
}

/// The child elements among `items`, in order.
pub fn child_elements(items: &[SlotItem]) -> Vec<Arc<dyn ElementWidget>> {
    items
        .iter()
        .filter_map(|item| match item {
            SlotItem::Element(element) => Some(element.clone()),
            SlotItem::Text(_) => None,
        })
        .collect()
}

/// Lay `items` out in `direction` within `area` according to their `constraints` along
/// it, at the full extent across it, and render each into its part.  Returns the
/// elements among them with the areas they were rendered into, for the container to
/// remember.
pub fn render_linear(
    items: &[SlotItem],
    constraints: &[SizeConstraint],
    direction: Direction,
    area: Rect,
    buf: &mut Buffer,
) -> Vec<(Arc<dyn ElementWidget>, Rect)> {
    let mut rendered = Vec::new();
    if items.is_empty() || area.is_empty() {
        return rendered;
    }
    let extent = match direction {
        Direction::Vertical => area.height,
        Direction::Horizontal => area.width,
    };
    let mut offset = 0;
    for (item, size) in items.iter().zip(allocate_space(extent, constraints)) {
        let item_area = match direction {
            Direction::Vertical => Rect::new(area.x, area.y + offset, area.width, size),
            Direction::Horizontal => Rect::new(area.x + offset, area.y, size, area.height),
        };
        offset += size;
        render_item(item, item_area, buf);
        if let SlotItem::Element(element) = item {
            rendered.push((element.clone(), item_area));
        }
    }
    rendered
}

//=============================================================================
// Rows and columns
//=============================================================================

/// The direction of a [`LinearElement`], as a type.
pub trait Axis: Send + Sync + 'static {
    /// The direction the children are laid out in.
    const DIRECTION: Direction;
}

/// The axis of a [`RowElement`].
pub struct Horizontal;

impl Axis for Horizontal {
    const DIRECTION: Direction = Direction::Horizontal;
}

/// The axis of a [`ColElement`].
pub struct Vertical;

impl Axis for Vertical {
    const DIRECTION: Direction = Direction::Vertical;
}

/// A container that lays the children in its main slot out along one axis, at its full
/// extent across it.  [`RowElement`] and [`ColElement`] are its two forms.
///
/// Along the axis it needs the sum of its items' minimums, can take at most the sum of
/// their maximums, and grows as much as its fastest-growing item; across the axis,
/// where it renders every item at its full extent, it needs the largest of their
/// minimums, can take at most the largest of their maximums, and grows as much as its
/// fastest-growing item.  A row determines its items' widths in the width pass and
/// allocates its width among them to ask their heights; a column asks its items'
/// heights at its full width in the height pass.  A constraint specified in the
/// element's `width` or `height` property (see
/// [`parse_size_constraint`](crate::constraints::parse_size_constraint)) is used
/// instead of the calculated one, and includes any padding specified in its `padding`
/// property, which is otherwise added to the calculated one; either way, margins
/// specified in its `margins` property are added on top.  Margins are kept clear
/// outside the element when rendering, and padding inside it, around the children.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct LinearElement<A: Axis> {
    base: ElementWidgetBase,
    /// The items' constraints along the axis, determined during layout, which is all
    /// the element needs to lay them out when rendering.
    along: Mutex<Vec<SizeConstraint>>,
    children: Children,
    axis: PhantomData<A>,
}

/// A container that arranges the children in its main slot horizontally.  Each is
/// rendered at the row's full height, with its width determined by
/// [`allocate_space`].
pub type RowElement = LinearElement<Horizontal>;

/// A container that arranges the children in its main slot vertically.  Each is
/// rendered at the column's full width, with its height determined by
/// [`allocate_space`].
pub type ColElement = LinearElement<Vertical>;

impl<A: Axis> LinearElement<A> {
    /// Create the container for the element `id`, reporting errors to `error_reporter`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            along: Mutex::new(Vec::new()),
            children: Children::new(),
            axis: PhantomData,
        })
    }

    /// The direction the children are laid out in.
    pub fn direction(&self) -> Direction {
        A::DIRECTION
    }

    /// The items in the main slot.
    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// A child's input handling changed its layout: so has ours, maybe.
    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && ElementWidgetImpl::child_layout_changed(self)
    }
}

impl<A: Axis> ElementWidgetImpl for LinearElement<A> {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        let changed = self.base.set_slot(name, items);
        self.children.retain(&child_elements(&self.items()));
        changed
    }

    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            // The items' width passes run whatever the element's own width is.
            let widths: Vec<SizeConstraint> = self
                .items()
                .iter()
                .map(|item| item_width(item, metrics))
                .collect();
            let calculated = match A::DIRECTION {
                Direction::Horizontal => {
                    let total = sum(&widths);
                    *self.along.lock() = widths;
                    total
                }
                Direction::Vertical => covering(&widths),
            };
            let padding = self.base.padding();
            let margins = self.base.margins();
            self.base
                .get_width_prop()
                .unwrap_or_else(|| calculated.with_margin(padding.left, padding.right))
                .with_margin(margins.left, margins.right)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let items = self.items();
            let padding = self.base.padding();
            let margins = self.base.margins();
            let width = width
                .saturating_sub(margins.horizontal())
                .saturating_sub(padding.horizontal());
            let calculated = match A::DIRECTION {
                Direction::Horizontal => {
                    // Each item is as wide as its share of the row.
                    let widths = allocate_space(width, &self.along.lock());
                    let heights: Vec<SizeConstraint> = items
                        .iter()
                        .zip(widths)
                        .map(|(item, width)| item_height(item, width))
                        .collect();
                    covering(&heights)
                }
                Direction::Vertical => {
                    // Each item is as wide as the column.
                    let heights: Vec<SizeConstraint> =
                        items.iter().map(|item| item_height(item, width)).collect();
                    let total = sum(&heights);
                    *self.along.lock() = heights;
                    total
                }
            };
            self.base
                .get_height_prop()
                .unwrap_or_else(|| calculated.with_margin(padding.top, padding.bottom))
                .with_margin(margins.top, margins.bottom)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Not to be rendered until the constraints (and the items' along the axis) have
        // been determined.
        if self.base.needs_constraints() {
            return;
        }
        let items = self.items();
        let along = self.along.lock().clone();
        let area = self.base.padding().inset(self.base.margins().inset(area));
        let rendered = render_linear(&items, &along, A::DIRECTION, area, buf);
        self.children.rendered(area, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(area)
            .unwrap_or_else(|| rect_center(area))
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
        let changed =
            self.children
                .route_focus(&child_elements(&self.items()), Some(A::DIRECTION), event);
        self.after_routing(changed)
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let changed = self
            .children
            .route_resize(&child_elements(&self.items()), event);
        self.after_routing(changed)
    }
}

//=============================================================================
// Stacks
//=============================================================================

/// A container that renders all of the children in its main slot in the same place, in
/// order, so that the last child renders on top of the others.  Mouse events go to the
/// topmost child under the pointer first.
///
/// In each dimension it needs the largest of its items' minimums, can take at most the
/// largest of their maximums, and grows as much as its fastest-growing item, unless a
/// constraint is specified in its `width` or `height` property (see
/// [`parse_size_constraint`](crate::constraints::parse_size_constraint)), which
/// includes any padding specified in its `padding` property, otherwise added to the
/// calculated one; either way, margins specified in its `margins` property are added
/// on top.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct StackElement {
    base: ElementWidgetBase,
    children: Children,
}

impl StackElement {
    /// Create the stack for the element `id`, reporting errors to `error_reporter`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            children: Children::new(),
        })
    }

    /// The items in the main slot.
    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// A child's input handling changed its layout: so has ours, maybe.
    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && ElementWidgetImpl::child_layout_changed(self)
    }
}

impl ElementWidgetImpl for StackElement {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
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
            let padding = self.base.padding();
            let margins = self.base.margins();
            self.base
                .get_width_prop()
                .unwrap_or_else(|| covering(&widths).with_margin(padding.left, padding.right))
                .with_margin(margins.left, margins.right)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let padding = self.base.padding();
            let margins = self.base.margins();
            let width = width
                .saturating_sub(margins.horizontal())
                .saturating_sub(padding.horizontal());
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .map(|item| item_height(item, width))
                .collect();
            self.base
                .get_height_prop()
                .unwrap_or_else(|| covering(&heights).with_margin(padding.top, padding.bottom))
                .with_margin(margins.top, margins.bottom)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = self.base.padding().inset(self.base.margins().inset(area));
        let items = self.items();
        let mut rendered = Vec::new();
        for item in &items {
            render_item(item, area, buf);
            if let SlotItem::Element(element) = item {
                rendered.push((element.clone(), area));
            }
        }
        // The last rendered is on top, so it is tried first for mouse events.
        rendered.reverse();
        self.children.rendered(area, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(area)
            .unwrap_or_else(|| rect_center(area))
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
        let changed = self
            .children
            .route_focus(&child_elements(&self.items()), None, event);
        self.after_routing(changed)
    }

    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let changed = self
            .children
            .route_resize(&child_elements(&self.items()), event);
        self.after_routing(changed)
    }
}
