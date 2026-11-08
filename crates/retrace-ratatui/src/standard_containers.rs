//! The standard containers: elements that lay the children in their main slot out, and
//! route input to them.
//!
//! - [`RowElement`] arranges its children horizontally.  Each is rendered at the row's
//!   full height, with its width determined by
//!   [`allocate_space`].
//! - [`ColElement`] does the same vertically: each child is rendered at the column's
//!   full width, with its height determined by `allocate_space`.
//!
//!   Both put the number of cells specified in their `gap` property, if any, between
//!   each pair of children.  Extra space in either direction goes first to the children
//!   that grow, up to their maximums; when that doesn't fill the container, the
//!   `justify` property says where the children go along its direction, and the
//!   `align` property where each goes across it: packed at the start (the default), the
//!   end, or the middle.
//! - [`StackElement`] renders all of its children in the same place, in order, so that
//!   the last child renders on top of the others.  Its `justify` property places each
//!   child horizontally and its `align` property vertically, in the same way.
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
    Justify, SizeConstraint, allocate_space, covering, item_height, item_width, sum, wrap_text,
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
pub fn render_item(item: &SlotItem, area: Rect, buf: &mut Buffer) {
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

/// The space that `gap` cells between each pair of `count` items take in all.
pub fn gaps_between(gap: u16, count: usize) -> u16 {
    let pairs = u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX);
    gap.saturating_mul(pairs)
}

/// The constraints of a container's items in both dimensions, determined during
/// layout, which is what the container needs to lay them out when rendering.
#[derive(Clone, Debug, Default)]
pub struct ItemConstraints {
    /// Each item's width constraint.
    pub widths: Vec<SizeConstraint>,
    /// Each item's height constraint.
    pub heights: Vec<SizeConstraint>,
}

/// How [`render_linear`] lays items out: the direction, the spacing between them, and
/// their placement along and across the direction.  Containers build these from their
/// properties; other elements that lay content out linearly use [`ROW`](Self::ROW) or
/// [`COL`](Self::COL).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinearLayoutOptions {
    /// The direction the items are laid out in.
    pub direction: Direction,
    /// The cells left between each pair of items.
    pub gap: u16,
    /// How the items are placed along the direction.
    pub justify: Justify,
    /// How each item is placed across the direction.
    pub align: Justify,
}

impl LinearLayoutOptions {
    /// Items side by side, with nothing between them, packed at the top left.
    pub const ROW: Self = Self {
        direction: Direction::Horizontal,
        gap: 0,
        justify: Justify::Start,
        align: Justify::Start,
    };

    /// Items one above the other, with nothing between them, packed at the top left.
    pub const COL: Self = Self {
        direction: Direction::Vertical,
        gap: 0,
        justify: Justify::Start,
        align: Justify::Start,
    };

    /// The space the gaps between `count` items take in all.
    pub fn gaps_between(&self, count: usize) -> u16 {
        gaps_between(self.gap, count)
    }

    /// Divide `extent` cells along the direction among items with the given
    /// `constraints`: the offset of the first item, and the size of each.  The gaps are
    /// taken out first, and the items share the rest according to [`allocate_space`];
    /// the justification says where any space they leave goes.
    pub fn allocate(&self, extent: u16, constraints: &[SizeConstraint]) -> (u16, Vec<u16>) {
        let shared = extent.saturating_sub(self.gaps_between(constraints.len()));
        let sizes = allocate_space(shared, constraints);
        let used = sizes
            .iter()
            .fold(0u16, |total, size| total.saturating_add(*size));
        (self.justify.offset(shared, used), sizes)
    }

    /// The extent across the direction that each item with the given `constraints` in
    /// that dimension is rendered at, within `extent`.
    pub fn extents_across(&self, extent: u16, constraints: &[SizeConstraint]) -> Vec<u16> {
        constraints
            .iter()
            .map(|c| self.align.place(extent, c).1)
            .collect()
    }
}

/// Lay `items` out within `area` as `options` say, according to their `constraints`,
/// and render each into its part.  Returns the elements among them with the areas they
/// were rendered into, for the container to remember.
pub fn render_linear(
    items: &[SlotItem],
    constraints: &ItemConstraints,
    options: LinearLayoutOptions,
    area: Rect,
    buf: &mut Buffer,
) -> Vec<(Arc<dyn ElementWidget>, Rect)> {
    let mut rendered = Vec::new();
    if items.is_empty() || area.is_empty() {
        return rendered;
    }
    let (extent, cross, along, across) = match options.direction {
        Direction::Vertical => (
            area.height,
            area.width,
            &constraints.heights,
            &constraints.widths,
        ),
        Direction::Horizontal => (
            area.width,
            area.height,
            &constraints.widths,
            &constraints.heights,
        ),
    };
    let (start, sizes) = options.allocate(extent, along);
    let mut offset = start;
    for ((item, size), constraint) in items.iter().zip(sizes).zip(across) {
        // The gaps may not have fit; nothing is rendered past the end.
        if offset >= extent {
            break;
        }
        let size = size.min(extent - offset);
        let (cross_offset, cross_size) = options.align.place(cross, constraint);
        let item_area = match options.direction {
            Direction::Vertical => {
                Rect::new(area.x + cross_offset, area.y + offset, cross_size, size)
            }
            Direction::Horizontal => {
                Rect::new(area.x + offset, area.y + cross_offset, size, cross_size)
            }
        };
        offset = offset.saturating_add(size).saturating_add(options.gap);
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
/// The number of cells specified in its `gap` property is put between each pair of
/// children, which adds to the calculated constraint along the axis and is taken out
/// of the space shared among the children; it has no effect with fewer than two.
/// Extra space in either direction goes first to the children that grow, up to their
/// maximums.  When that doesn't fill the element, its `justify` property says where
/// the children go along the axis and its `align` property where each goes across it
/// (see [`Justify`]): packed at the start, the default for both, the end, or the
/// middle.  The constraints it reports are the same either way; justification and
/// alignment only decide what it does with the space it is given.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct LinearElement<A: Axis> {
    base: ElementWidgetBase,
    /// The items' constraints, determined during layout, which is all the element
    /// needs to lay them out when rendering.
    constraints: Mutex<ItemConstraints>,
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
            constraints: Mutex::default(),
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

    /// How the children are laid out: along the axis, with the gap specified in the
    /// `gap` property, if any, between them, and placed as the `justify` and `align`
    /// properties say, or at the start.
    fn layout_options(&self) -> LinearLayoutOptions {
        LinearLayoutOptions {
            direction: A::DIRECTION,
            gap: self.base.get_gap_prop().unwrap_or(0),
            justify: self.base.get_justify_prop().unwrap_or_default(),
            align: self.base.get_align_prop().unwrap_or_default(),
        }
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
                    let gaps = self.layout_options().gaps_between(widths.len());
                    sum(&widths).with_margin(0, gaps)
                }
                Direction::Vertical => covering(&widths),
            };
            self.constraints.lock().widths = widths;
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
            let options = self.layout_options();
            let mut constraints = self.constraints.lock();
            // Each item is as wide as it will be rendered: its share of a row, or its
            // place across a column.
            let widths: Vec<u16> = match A::DIRECTION {
                Direction::Horizontal => options.allocate(width, &constraints.widths).1,
                Direction::Vertical => options.extents_across(width, &constraints.widths),
            };
            let heights: Vec<SizeConstraint> = items
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let calculated = match A::DIRECTION {
                Direction::Horizontal => covering(&heights),
                Direction::Vertical => {
                    let gaps = options.gaps_between(heights.len());
                    sum(&heights).with_margin(0, gaps)
                }
            };
            constraints.heights = heights;
            self.base
                .get_height_prop()
                .unwrap_or_else(|| calculated.with_margin(padding.top, padding.bottom))
                .with_margin(margins.top, margins.bottom)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Not to be rendered until the constraints (and the items') have been
        // determined.
        if self.base.needs_constraints() {
            return;
        }
        let items = self.items();
        let constraints = self.constraints.lock().clone();
        let area = self.base.padding().inset(self.base.margins().inset(area));
        let rendered = render_linear(&items, &constraints, self.layout_options(), area, buf);
        self.children.rendered(area, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(area)
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.children.focus_cursor(area)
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
///
/// Each child grows into the stack's space as far as its growth factors and maximums
/// let it.  When that doesn't fill the stack, its `justify` property says where the
/// child goes horizontally and its `align` property where it goes vertically (see
/// [`Justify`]): at the start, the default for both, the end, or the middle.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct StackElement {
    base: ElementWidgetBase,
    /// The items' constraints, determined during layout, which is all the element
    /// needs to place them when rendering.
    constraints: Mutex<ItemConstraints>,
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
            constraints: Mutex::default(),
            children: Children::new(),
        })
    }

    /// The items in the main slot.
    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_MAIN)
    }

    /// How each child is placed horizontally (the `justify` property) and vertically
    /// (the `align` property); at the start unless told otherwise.
    fn placement(&self) -> (Justify, Justify) {
        (
            self.base.get_justify_prop().unwrap_or_default(),
            self.base.get_align_prop().unwrap_or_default(),
        )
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
            let calculated = covering(&widths);
            self.constraints.lock().widths = widths;
            self.base
                .get_width_prop()
                .unwrap_or_else(|| calculated.with_margin(padding.left, padding.right))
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
            // Each item is as wide as it will be rendered.
            let (justify, _) = self.placement();
            let mut constraints = self.constraints.lock();
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .zip(&constraints.widths)
                .map(|(item, w)| item_height(item, justify.place(width, w).1))
                .collect();
            let calculated = covering(&heights);
            constraints.heights = heights;
            self.base
                .get_height_prop()
                .unwrap_or_else(|| calculated.with_margin(padding.top, padding.bottom))
                .with_margin(margins.top, margins.bottom)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = self.base.padding().inset(self.base.margins().inset(area));
        let items = self.items();
        let (justify, align) = self.placement();
        let constraints = self.constraints.lock().clone();
        let mut rendered = Vec::new();
        for ((item, w), h) in items
            .iter()
            .zip(&constraints.widths)
            .zip(&constraints.heights)
        {
            let (x, width) = justify.place(area.width, w);
            let (y, height) = align.place(area.height, h);
            let item_area = Rect::new(area.x + x, area.y + y, width, height);
            render_item(item, item_area, buf);
            if let SlotItem::Element(element) = item {
                rendered.push((element.clone(), item_area));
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

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.children.focus_cursor(area)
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
