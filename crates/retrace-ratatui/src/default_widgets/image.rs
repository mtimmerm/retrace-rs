//! The default image: terminals show no images, so it shows the element's alternative
//! content instead.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use retrace::{ElementId, ErrorReporter, IFACE_IMAGE, SLOT_ALT};

use super::spacing::{inner_area, inner_width, outer_height, outer_width};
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

/// An image, shown as the content of its [`alt`](SLOT_ALT) slot laid out as a column,
/// since a terminal shows no images.  The `src` property and the `description` slot
/// are ignored.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct Image {
    base: ElementWidgetBase,
    #[allow(dead_code)]
    theme: Arc<Theme>,
    children: Children,
    constraints: Mutex<ItemConstraints>,
}

impl Image {
    /// Create the image for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            children: Children::new(),
            constraints: Mutex::default(),
        })
    }

    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_ALT)
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }
}

impl ElementWidgetImpl for Image {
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
            let content = covering(&widths);
            self.constraints.lock().widths = widths;
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let inner = inner_width(&self.base, width);
            let mut constraints = self.constraints.lock();
            let widths = LinearLayoutOptions::COL.extents_across(inner, &constraints.widths);
            let heights: Vec<SizeConstraint> = self
                .items()
                .iter()
                .zip(widths)
                .map(|(item, width)| item_height(item, width))
                .collect();
            let content = sum(&heights);
            constraints.heights = heights;
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let area = inner_area(&self.base, area);
        let constraints = self.constraints.lock().clone();
        let rendered = render_linear(
            &self.items(),
            &constraints,
            LinearLayoutOptions::COL,
            area,
            buf,
        );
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

/// Register the image style: `alt`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    let theme = theme.clone();
    host.register(
        IFACE_IMAGE,
        "alt",
        move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
            Image::new(id, iface, style, errors, theme.clone()) as Arc<dyn ElementWidget>
        },
    );
}
