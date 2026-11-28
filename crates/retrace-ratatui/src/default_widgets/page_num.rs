//! The default page components: the current page with a pager below it, as arrows
//! around the page number or as dots.

use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::{Direction, Position, Rect};
use retrace_core::{
    ElementId, ErrorReporter, IFACE_PAGE_NUM, INPUT_VALUE, PROP_PAGE_COUNT, PROP_PAGE_NUMBER,
    PropValue, SLOT_CURRENT_PAGE,
};

use super::control::{Control, is_enabled, is_focusable};
use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::text::width_of;
use super::theme::Theme;
use crate::constraints::{Justify, SizeConstraint, covering, item_height, item_width, sum};
use crate::container::Children;
use crate::host::RatatuiUiHost;
use crate::standard_containers::{
    ItemConstraints, LinearLayoutOptions, child_elements, render_linear,
};
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, FocusEvent,
    FocusEventKind, SlotItem, TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The look of a [`PageNum`]'s pager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageNumVariant {
    /// Arrows around the page number and count: `◀ 2 / 5 ▶`.
    Pager,
    /// A dot per page, the current one filled: `○ ● ○ ○ ○`.
    Dots,
}

impl PageNumVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "pager" => Self::Pager,
            "dots" => Self::Dots,
            _ => return None,
        })
    }
}

/// A page component: the children of its [`currentPage`](SLOT_CURRENT_PAGE) slot laid
/// out as a column, with a pager centered below them showing where the
/// [`pageNumber`](PROP_PAGE_NUMBER) property (zero-based) is among the
/// [`pageCount`](PROP_PAGE_COUNT) pages.  The `prevPage` and `nextPage` slots are not
/// shown.
///
/// The pager can take the focus when the element is enabled and the application
/// listens for anything; Left and Page Up then go to the previous page, Right and Page
/// Down to the next, and Home and End to the first and last, as does a left mouse
/// press on an arrow or a dot.  A new page number is reported as the element's value
/// if the application listens for it.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct PageNum {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: PageNumVariant,
    control: Control,
    children: Children,
    constraints: Mutex<ItemConstraints>,
    /// The pager's area when last rendered, for telling what a mouse press hit.
    last_pager: Mutex<Rect>,
}

impl PageNum {
    /// Create the page component for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: PageNumVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            control: Control::new(),
            children: Children::new(),
            constraints: Mutex::default(),
            last_pager: Mutex::default(),
        })
    }

    /// The number of pages.
    pub fn page_count(&self) -> usize {
        self.base
            .prop(PROP_PAGE_COUNT)
            .as_number()
            .map_or(0, |n| n.max(0.0) as usize)
    }

    /// The current page number, zero-based.
    pub fn page_number(&self) -> usize {
        self.base
            .prop(PROP_PAGE_NUMBER)
            .as_number()
            .map_or(0, |n| n.max(0.0) as usize)
    }

    fn items(&self) -> Vec<SlotItem> {
        self.base.slot_items(SLOT_CURRENT_PAGE)
    }

    /// The pager's text.
    fn pager(&self) -> String {
        let symbols = &self.theme.symbols;
        let count = self.page_count();
        let number = self.page_number();
        match self.variant {
            PageNumVariant::Pager => {
                format!(
                    "{} {} / {} {}",
                    symbols.prev,
                    number + 1,
                    count,
                    symbols.next
                )
            }
            PageNumVariant::Dots => (0..count)
                .map(|i| {
                    if i == number {
                        symbols.dot_on
                    } else {
                        symbols.dot_off
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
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

    /// The content's and the pager's areas when the element is rendered into `area`.
    fn areas(&self, area: Rect) -> (Rect, Rect) {
        let inner = inner_area(&self.base, area);
        let pager_h = u16::from(inner.height > 0 && self.page_count() > 0);
        let content = Rect::new(inner.x, inner.y, inner.width, inner.height - pager_h);
        let text_w = width_of(&self.pager()).min(inner.width);
        let x = Justify::Center.offset(inner.width, text_w);
        let pager = Rect::new(inner.x + x, content.bottom(), text_w, pager_h);
        (content, pager)
    }

    /// Go to page `number`, if it is another page, and report it if listened for.
    fn go_to<E>(&self, number: usize, event: &mut WidgetEvent<E>) {
        let count = self.page_count();
        if !is_enabled(&self.base) || count == 0 {
            return;
        }
        let number = number.min(count - 1);
        if number == self.page_number() {
            return;
        }
        let value = PropValue::from(number as f64);
        self.base.store_prop(PROP_PAGE_NUMBER, &value);
        if self.base.listens_for(INPUT_VALUE) {
            event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
        } else {
            event.consume();
        }
    }

    fn after_routing(&self, child_changed: bool) -> bool {
        child_changed && self.base().invalidate_constraints()
    }
}

impl ElementWidgetImpl for PageNum {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    /// The current page number.
    fn get_value(&self) -> Option<PropValue<'static>> {
        Some(PropValue::Number(self.page_number() as f64))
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
            let content = covering(&[
                covering(&widths),
                SizeConstraint::fixed(width_of(&self.pager())),
            ]);
            self.constraints.lock().widths = widths;
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let inner = inner_width(&self.base, width);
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
            let pager = u16::from(self.page_count() > 0);
            let content = sum(&heights).with_margin(0, gaps + pager);
            constraints.heights = heights;
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let (content, pager) = self.areas(area);
        *self.last_pager.lock() = pager;
        let constraints = self.constraints.lock().clone();
        let rendered = render_linear(
            &self.items(),
            &constraints,
            self.layout_options(),
            content,
            buf,
        );
        self.children.rendered(content, rendered);
        if pager.is_empty() {
            return;
        }
        let enabled = is_enabled(&self.base);
        let style = if enabled {
            self.theme.accent
        } else {
            self.theme.dim
        };
        buf.set_stringn(
            pager.x,
            pager.y,
            self.pager(),
            usize::from(pager.width),
            style,
        );
        if enabled && self.control.is_focused() {
            buf.set_style(pager, self.theme.focus);
        }
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        let (content, pager) = self.areas(area);
        if self.control.is_focused() {
            return rect_center(pager);
        }
        self.children
            .focus_center(content)
            .unwrap_or_else(|| rect_center(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        let (content, _) = self.areas(area);
        self.children.focus_cursor(content)
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if !self.control.is_focused() {
            let changed = self.children.route_key(event);
            return self.after_routing(changed);
        }
        let number = self.page_number();
        match event.event.code {
            KeyCode::Left | KeyCode::PageUp if number > 0 => self.go_to(number - 1, event),
            KeyCode::Right | KeyCode::PageDown => self.go_to(number + 1, event),
            KeyCode::Home => self.go_to(0, event),
            KeyCode::End => self.go_to(usize::MAX, event),
            _ => {}
        }
        false
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let point = Position::new(event.event.column, event.event.row);
        let pager = *self.last_pager.lock();
        if pager.contains(point) {
            let had_focus = self.children.has_focus();
            let pressed = self
                .control
                .handle_press(&self.base, is_focusable(&self.base), event);
            if pressed && event.focus && had_focus {
                let mut blur = WidgetEvent::new(FocusEvent::new(FocusEventKind::Blur, point, None));
                blur.focus = true;
                self.children.route_focus(
                    &child_elements(&self.items()),
                    Some(Direction::Vertical),
                    &mut blur,
                );
                event.inputs.append(&mut blur.inputs);
            }
            if pressed {
                let number = self.page_number();
                let column = usize::from(point.x - pager.x);
                match self.variant {
                    PageNumVariant::Pager if column == 0 && number > 0 => {
                        self.go_to(number - 1, event);
                    }
                    PageNumVariant::Pager if column + 1 == usize::from(pager.width) => {
                        self.go_to(number + 1, event);
                    }
                    // The dots are two columns apart.
                    PageNumVariant::Dots if column % 2 == 0 => self.go_to(column / 2, event),
                    _ => {}
                }
            }
            return false;
        }
        let was_pager = self.control.is_focused();
        let changed = self.children.route_mouse(event);
        if was_pager && event.focus {
            let mut blur = WidgetEvent::new(FocusEvent::new(FocusEventKind::Blur, point, None));
            blur.focus = true;
            self.control.handle_focus(&self.base, false, &mut blur);
            event.inputs.append(&mut blur.inputs);
        }
        event.focus = self.control.is_focused() || self.children.has_focus();
        self.after_routing(changed)
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        use FocusEventKind::*;
        let children = child_elements(&self.items());
        let focusable = is_focusable(&self.base) && self.page_count() > 0;
        if event.event.kind == FocusEventKind::Target {
            // The target is the pager, or something in the content.  Whichever takes the
            // focus takes it from the other.
            let mut changed = false;
            let had_pager = self.control.is_focused();
            event.focus = had_pager;
            self.control.handle_focus(&self.base, focusable, event);
            if event.focus && !had_pager {
                changed |= self.children.blur(&mut event.inputs);
            } else {
                event.focus = false;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
                if event.focus && had_pager {
                    let mut blur = WidgetEvent::new(FocusEvent::new(
                        FocusEventKind::Blur,
                        event.event.center,
                        None,
                    ));
                    blur.focus = true;
                    self.control.handle_focus(&self.base, focusable, &mut blur);
                    event.inputs.append(&mut blur.inputs);
                }
            }
            event.focus = self.control.is_focused() || self.children.has_focus();
            return self.after_routing(changed);
        }
        let mut changed = false;
        // The content comes first in tab order, then the pager.
        let forward = matches!(event.event.kind, Forward | Down | Right);
        let pager = |event: &mut WidgetEvent<FocusEvent>| {
            event.focus = self.control.is_focused();
            self.control.handle_focus(&self.base, focusable, event);
            event.focus
        };
        if event.event.kind == Blur {
            if self.control.is_focused() {
                pager(event);
            }
            if self.children.has_focus() {
                event.focus = true;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
            }
            event.focus = false;
            return self.after_routing(changed);
        }
        let had_pager = self.control.is_focused();
        let had_children = self.children.has_focus();
        let mut done = false;
        if had_children {
            event.focus = true;
            changed |= self
                .children
                .route_focus(&children, Some(Direction::Vertical), event);
            done = event.focus;
            if !done && forward {
                done = pager(event);
            }
        } else if had_pager {
            pager(event);
            if !forward {
                event.focus = false;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
                done = event.focus;
            }
        } else if forward {
            event.focus = false;
            changed |= self
                .children
                .route_focus(&children, Some(Direction::Vertical), event);
            done = event.focus;
            if !done {
                done = pager(event);
            }
        } else {
            done = pager(event);
            if !done {
                event.focus = false;
                changed |= self
                    .children
                    .route_focus(&children, Some(Direction::Vertical), event);
                done = event.focus;
            }
        }
        event.focus = done;
        self.after_routing(changed)
    }
}

/// Register the page styles: `pager` and `dots`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("pager", PageNumVariant::Pager),
        ("dots", PageNumVariant::Dots),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_PAGE_NUM,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                PageNum::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
