//! The default lists: the items in a column, plain, bulleted, or numbered.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use retrace::{ElementId, ErrorReporter, IFACE_LIST, SLOT_MAIN};

use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::theme::Theme;
use crate::constraints::{SizeConstraint, covering, item_height, item_width, sum};
use crate::container::Children;
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_item,
};
use crate::widget::{
    CHANGE_FOCUS, ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate,
    FocusEvent, SlotItem, TerminalMetrics, WidgetEvent, rect_center,
};

/// The look of a [`List`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListVariant {
    /// The items as they are.
    Plain,
    /// A bullet before each item.
    Bullets,
    /// A number before each item.
    Numbered,
}

impl ListVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "plain" => Self::Plain,
            "bullets" => Self::Bullets,
            "numbered" => Self::Numbered,
            _ => return None,
        })
    }
}

/// A list: the items of its main slot in a column, each after its marker (nothing, a
/// bullet, or its number) as the [`ListVariant`] says, with the `gap`, `justify`, and
/// `align` properties applying as in a column.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct List {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: ListVariant,
    children: Children,
    constraints: Mutex<ItemConstraints>,
}

impl List {
    /// Create the list for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: ListVariant,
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

    /// The marker before item `index` of `count`.
    fn marker(&self, index: usize) -> String {
        match self.variant {
            ListVariant::Plain => String::new(),
            ListVariant::Bullets => format!("{} ", self.theme.symbols.bullet),
            ListVariant::Numbered => format!("{}. ", index + 1),
        }
    }

    /// The columns the markers take, for `count` items.
    fn marker_width(&self, count: usize) -> u16 {
        match self.variant {
            ListVariant::Plain => 0,
            ListVariant::Bullets => 2,
            ListVariant::Numbered => count.max(1).to_string().len() as u16 + 2,
        }
    }

    fn layout_options(&self) -> LinearLayoutOptions {
        LinearLayoutOptions {
            direction: Direction::Vertical,
            gap: self.base.get_gap_prop().unwrap_or(0),
            justify: self.base.get_justify_prop().unwrap_or_default(),
            align: self.base.get_align_prop().unwrap_or_default(),
        }
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }
}

impl ElementWidgetImpl for List {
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
            let items = self.items();
            let widths: Vec<SizeConstraint> =
                items.iter().map(|item| item_width(item, metrics)).collect();
            let content = covering(&widths).with_margin(self.marker_width(items.len()), 0);
            self.constraints.lock().widths = widths;
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let items = self.items();
            let inner =
                inner_width(&self.base, width).saturating_sub(self.marker_width(items.len()));
            let options = self.layout_options();
            let mut constraints = self.constraints.lock();
            let widths = options.extents_across(inner, &constraints.widths);
            let heights: Vec<SizeConstraint> = items
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let gaps = options.gaps_between(heights.len());
            let content = sum(&heights).with_margin(0, gaps);
            constraints.heights = heights;
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = inner_area(&self.base, area);
        let items = self.items();
        let marker_width = self.marker_width(items.len()).min(area.width);
        let content = Rect::new(
            area.x + marker_width,
            area.y,
            area.width - marker_width,
            area.height,
        );
        let options = self.layout_options();
        let constraints = self.constraints.lock().clone();
        let (start, sizes) = options.allocate(content.height, &constraints.heights);
        let mut offset = start;
        let mut rendered = Vec::new();
        for (index, ((item, size), width)) in
            items.iter().zip(sizes).zip(&constraints.widths).enumerate()
        {
            if offset >= content.height {
                break;
            }
            let size = size.min(content.height - offset);
            let (x, width) = options.align.place(content.width, width);
            let item_area = Rect::new(content.x + x, content.y + offset, width, size);
            buf.set_stringn(
                area.x,
                item_area.y,
                self.marker(index),
                usize::from(marker_width),
                self.theme.dim,
            );
            render_item(item, item_area, buf);
            if let SlotItem::Element(element) = item {
                rendered.push((element.clone(), item_area));
            }
            offset = offset.saturating_add(size).saturating_add(options.gap);
        }
        self.children.rendered(area, rendered);
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        self.children
            .focus_center(inner_area(&self.base, area))
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.children.focus_cursor(inner_area(&self.base, area))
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

/// Register the list styles: `plain`, `bullets`, and `numbered`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("plain", ListVariant::Plain),
        ("bullets", ListVariant::Bullets),
        ("numbered", ListVariant::Numbered),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_LIST,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                List::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
