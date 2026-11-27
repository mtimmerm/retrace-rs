//! The default number inputs: a typed field, a spinner, and a slider.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::{Position, Rect};
use retrace_core::{
    ElementId, ErrorReporter, IFACE_NUMBER_INPUT, INPUT_VALUE, MSG_FOCUS, PROP_MAX_VALUE,
    PROP_MIN_VALUE, PROP_VALUE, PropValue,
};

use super::control::{Control, is_enabled, is_focusable};
use super::field::{FieldParts, LabelPos};
use super::spacing::{inner_area, inner_width, outer_height, outer_width};
use super::text::width_of;
use super::text_edit::{Edit, TextEdit};
use super::theme::Theme;
use crate::constraints::SizeConstraint;
use crate::host::RatatuiUiHost;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetControlContext, ElementWidgetImpl,
    ElementWidgetImplDelegate, FocusEvent, TerminalMetrics, WidgetEvent, WidgetInput, rect_center,
};

/// The property in which an application can say how much the arrow keys change a
/// number input's value: a number, `1` unless set.
pub const PROP_STEP: &str = "step";

/// The property in which an application can say how many decimal places a number
/// input shows: a number; unless set, none when the step is a whole number and two
/// otherwise.
pub const PROP_PRECISION: &str = "precision";

/// The look of a [`NumberInput`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberInputVariant {
    /// A typed field: the number is edited as text, and reported whenever the text is
    /// a number (an empty field reports no value).
    Field,
    /// A typed field between arrows: Up and Down (or Plus and Minus, or a press on an
    /// arrow) also change the value by the step.
    Spinner,
    /// A knob on a track between the minimum and the maximum, with the value beside
    /// it: the arrow keys move it by the step, Page Up and Page Down by ten steps, Home
    /// and End to the ends, and a press on the track moves it there.
    Slider,
}

impl NumberInputVariant {
    /// The variant of the element's `style` parameter.
    pub fn from_style(style: &str) -> Option<Self> {
        Some(match style {
            "field" => Self::Field,
            "spinner" => Self::Spinner,
            "slider" => Self::Slider,
            _ => return None,
        })
    }
}

/// A number input: its [`value`](PROP_VALUE) property (NaN for none), kept between its
/// [`minValue`](PROP_MIN_VALUE) and [`maxValue`](PROP_MAX_VALUE) properties where
/// they are set, with the label above it (unless the `label_pos` property says
/// otherwise) and any help and error text below.  The [`step`](PROP_STEP) and
/// [`precision`](PROP_PRECISION) properties tune it.
///
/// Changes are reported as the element's value if the application listens for it.
/// The control can take the focus when it is enabled and the application listens for
/// anything.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct NumberInput {
    base: ElementWidgetBase,
    theme: Arc<Theme>,
    variant: NumberInputVariant,
    control: Control,
    /// The text of a typed variant.
    edit: Mutex<TextEdit>,
    /// Whether the typed text isn't a number.
    invalid: AtomicBool,
    /// The control's area when last rendered, for telling what a mouse press hit.
    last_control: Mutex<Rect>,
}

impl NumberInput {
    /// Create the input for element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
        theme: Arc<Theme>,
        variant: NumberInputVariant,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
            theme,
            variant,
            control: Control::new(),
            edit: Mutex::new(TextEdit::new(false)),
            invalid: AtomicBool::new(false),
            last_control: Mutex::default(),
        })
    }

    /// The current value: the `value` property, as set by the application or the
    /// user; NaN for none.
    pub fn value(&self) -> f64 {
        self.base.prop(PROP_VALUE).as_number().unwrap_or(f64::NAN)
    }

    fn number_prop(&self, name: &str, default: f64) -> f64 {
        self.base
            .prop(name)
            .as_number()
            .filter(|n| n.is_finite())
            .unwrap_or(default)
    }

    fn step(&self) -> f64 {
        let step = self.number_prop(PROP_STEP, 1.0);
        if step > 0.0 { step } else { 1.0 }
    }

    fn precision(&self) -> usize {
        let default = if self.step().fract() == 0.0 { 0.0 } else { 2.0 };
        self.number_prop(PROP_PRECISION, default).max(0.0).round() as usize
    }

    /// The range, where set: the minimum and the maximum.
    fn range(&self) -> (f64, f64) {
        (
            self.number_prop(PROP_MIN_VALUE, f64::NEG_INFINITY),
            self.number_prop(PROP_MAX_VALUE, f64::INFINITY),
        )
    }

    /// `value` kept within the range.
    fn clamp(&self, value: f64) -> f64 {
        let (min, max) = self.range();
        value.clamp(min, max)
    }

    /// `value` as text, with the precision.
    fn format(&self, value: f64) -> String {
        if value.is_nan() {
            String::new()
        } else {
            format!("{:.*}", self.precision(), value)
        }
    }

    fn parts(&self) -> FieldParts {
        FieldParts::of(&self.base, &self.theme, LabelPos::Top)
    }

    /// The columns the number takes at most: the longer of the ends of the range, or
    /// a default.
    fn digits(&self) -> u16 {
        let (min, max) = self.range();
        [min, max]
            .into_iter()
            .filter(|n| n.is_finite())
            .map(|n| width_of(&self.format(n)))
            .max()
            .unwrap_or(0)
            .max(6)
    }

    fn control_width(&self) -> SizeConstraint {
        match self.variant {
            NumberInputVariant::Field => SizeConstraint::new(self.digits(), u16::MAX, 1.0),
            NumberInputVariant::Spinner => SizeConstraint::fixed(self.digits() + 4),
            NumberInputVariant::Slider => {
                SizeConstraint::new(10 + self.digits() + 1, u16::MAX, 1.0)
            }
        }
    }

    /// The control's area when the element is rendered into `area`.
    fn control_area(&self, area: Rect) -> Rect {
        let control = self
            .parts()
            .areas(inner_area(&self.base, area), self.control_width().max)
            .control;
        Rect::new(control.x, control.y, control.width, control.height.min(1))
    }

    /// The parts of the control when it is rendered into `control`: for a spinner,
    /// the previous arrow, the text, and the next arrow; for a slider, the track and
    /// the value; for a field, just the text.
    fn parts_of(&self, control: Rect) -> (Rect, Rect, Rect) {
        let w = control.width;
        match self.variant {
            NumberInputVariant::Field => (Rect::default(), control, Rect::default()),
            NumberInputVariant::Spinner => (
                Rect::new(control.x, control.y, w.min(2), control.height),
                Rect::new(
                    control.x + 2.min(w),
                    control.y,
                    w.saturating_sub(4),
                    control.height,
                ),
                Rect::new(
                    control.x + w.saturating_sub(2),
                    control.y,
                    w.min(2),
                    control.height,
                ),
            ),
            NumberInputVariant::Slider => {
                let digits = (self.digits() + 1).min(w);
                (
                    Rect::new(control.x, control.y, w - digits, control.height),
                    Rect::new(control.x + w - digits, control.y, digits, control.height),
                    Rect::default(),
                )
            }
        }
    }

    /// Set the value, if the input is enabled, and report it if listened for.
    fn set_value<E>(&self, value: f64, event: &mut WidgetEvent<E>) {
        if !is_enabled(&self.base) {
            return;
        }
        let value = if value.is_nan() {
            value
        } else {
            self.clamp(value)
        };
        if self.variant != NumberInputVariant::Slider {
            self.edit.lock().set_text(&self.format(value));
        }
        self.invalid.store(false, Ordering::Relaxed);
        let value = PropValue::from(value);
        self.base.store_prop(PROP_VALUE, &value);
        if self.base.listens_for(INPUT_VALUE) {
            event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
        } else {
            event.consume();
        }
    }

    /// Change the value by `steps` steps, from the minimum (or zero) if there is none.
    fn step_by<E>(&self, steps: f64, event: &mut WidgetEvent<E>) {
        let current = self.value();
        let from = if current.is_nan() {
            let (min, _) = self.range();
            if min.is_finite() { min } else { 0.0 }
        } else {
            current
        };
        self.set_value(from + steps * self.step(), event);
    }

    /// The typed text changed: take it as the value if it is a number.
    fn typed<E>(&self, event: &mut WidgetEvent<E>) {
        let text = self.edit.lock().text();
        let text = text.trim();
        if text.is_empty() {
            self.invalid.store(false, Ordering::Relaxed);
            let value = PropValue::from(f64::NAN);
            self.base.store_prop(PROP_VALUE, &value);
            if self.base.listens_for(INPUT_VALUE) {
                event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
            }
        } else if let Ok(value) = text.parse::<f64>()
            && value.is_finite()
        {
            self.invalid.store(false, Ordering::Relaxed);
            let value = PropValue::from(value);
            self.base.store_prop(PROP_VALUE, &value);
            if self.base.listens_for(INPUT_VALUE) {
                event.send(self.base.id(), WidgetInput::Value(INPUT_VALUE, value), true);
            }
        } else {
            self.invalid.store(true, Ordering::Relaxed);
        }
        event.consume();
    }

    /// The value at `column` of a slider track `track` wide.
    fn value_at(&self, track: Rect, column: u16) -> f64 {
        let (min, max) = self.range();
        if !min.is_finite() || !max.is_finite() || track.width < 2 {
            return self.value();
        }
        let ratio = f64::from(column.saturating_sub(track.x)) / f64::from(track.width - 1);
        let step = self.step();
        min + ((max - min) * ratio / step).round() * step
    }
}

impl ElementWidgetImpl for NumberInput {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    fn get_value(&self) -> Option<PropValue<'static>> {
        let value = self.value();
        (!value.is_nan()).then_some(PropValue::Number(value))
    }

    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        let changed = self.base.set_prop(name, value);
        if name == PROP_VALUE && self.variant != NumberInputVariant::Slider {
            let text = self.format(self.value());
            self.edit.lock().set_text(&text);
            self.invalid.store(false, Ordering::Relaxed);
        }
        changed
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        self.base.layout_width(|| {
            let content = self.parts().width(self.control_width());
            outer_width(&self.base, content)
        })
    }

    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.base.layout_height(width, || {
            let content = self
                .parts()
                .height(inner_width(&self.base, width), |_| SizeConstraint::fixed(1));
            outer_height(&self.base, content)
        })
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        if self.base.needs_constraints() {
            return;
        }
        let theme = &self.theme;
        let enabled = is_enabled(&self.base);
        let focused = enabled && self.control.is_focused();
        let inner = inner_area(&self.base, area);
        let control = self
            .parts()
            .render(theme, inner, buf, enabled, self.control_width().max);
        let control = Rect::new(control.x, control.y, control.width, control.height.min(1));
        *self.last_control.lock() = control;
        if control.is_empty() {
            return;
        }
        let style = if !enabled {
            theme.dim
        } else if self.invalid.load(Ordering::Relaxed) {
            theme.error
        } else {
            theme.text
        };
        let (first, second, third) = self.parts_of(control);
        match self.variant {
            NumberInputVariant::Field | NumberInputVariant::Spinner => {
                if self.variant == NumberInputVariant::Spinner {
                    let arrows = if enabled { theme.accent } else { theme.dim };
                    let prev = format!("{} ", theme.symbols.prev);
                    let next = format!(" {}", theme.symbols.next);
                    buf.set_stringn(first.x, first.y, prev, usize::from(first.width), arrows);
                    buf.set_stringn(third.x, third.y, next, usize::from(third.width), arrows);
                }
                buf.set_style(second, theme.input);
                self.edit.lock().render(second, buf, style, None);
            }
            NumberInputVariant::Slider => {
                let (min, max) = self.range();
                let value = self.value();
                let track = first;
                let knob_style = if enabled { theme.accent } else { theme.dim };
                for x in track.left()..track.right() {
                    buf.set_stringn(x, track.y, theme.symbols.track, 1, theme.border);
                }
                if min.is_finite()
                    && max.is_finite()
                    && max > min
                    && !value.is_nan()
                    && track.width > 0
                {
                    let ratio = ((value - min) / (max - min)).clamp(0.0, 1.0);
                    let x = track.x + (ratio * f64::from(track.width - 1)).round() as u16;
                    buf.set_stringn(x, track.y, theme.symbols.knob, 1, knob_style);
                }
                let text = self.format(value);
                let x = second.x + 1.min(second.width);
                buf.set_stringn(
                    x,
                    second.y,
                    &text,
                    usize::from(second.width.saturating_sub(1)),
                    style,
                );
                if focused {
                    buf.set_style(track, theme.focus);
                }
            }
        }
    }

    fn get_focus_center(&self, area: Rect) -> Position {
        rect_center(self.control_area(area))
    }

    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        if self.variant == NumberInputVariant::Slider
            || !self.control.is_focused()
            || !is_enabled(&self.base)
        {
            return None;
        }
        let (_, text_area, _) = self.parts_of(self.control_area(area));
        if text_area.is_empty() {
            return None;
        }
        Some(self.edit.lock().cursor(text_area))
    }

    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if !is_enabled(&self.base) {
            return false;
        }
        let key = event.event;
        match self.variant {
            NumberInputVariant::Slider => {
                let (min, max) = self.range();
                match key.code {
                    KeyCode::Left | KeyCode::Down => self.step_by(-1.0, event),
                    KeyCode::Right | KeyCode::Up => self.step_by(1.0, event),
                    KeyCode::PageDown => self.step_by(-10.0, event),
                    KeyCode::PageUp => self.step_by(10.0, event),
                    KeyCode::Home if min.is_finite() => self.set_value(min, event),
                    KeyCode::End if max.is_finite() => self.set_value(max, event),
                    _ => {}
                }
            }
            NumberInputVariant::Spinner
                if matches!(
                    key.code,
                    KeyCode::Up | KeyCode::Down | KeyCode::Char('+') | KeyCode::Char('-')
                ) =>
            {
                let steps = match key.code {
                    KeyCode::Up | KeyCode::Char('+') => 1.0,
                    _ => -1.0,
                };
                self.step_by(steps, event);
            }
            _ => {
                // The lock is released before `typed` takes it again.
                let outcome = self.edit.lock().handle_key(&key);
                match outcome {
                    Edit::Ignored => {}
                    Edit::Moved => event.consume(),
                    Edit::Changed => self.typed(event),
                }
            }
        }
        false
    }

    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let pressed = self
            .control
            .handle_press(&self.base, is_focusable(&self.base), event);
        if !pressed || !is_enabled(&self.base) {
            return false;
        }
        let point = Position::new(event.event.column, event.event.row);
        let control = *self.last_control.lock();
        let (first, _, third) = self.parts_of(control);
        match self.variant {
            NumberInputVariant::Spinner if first.contains(point) => self.step_by(-1.0, event),
            NumberInputVariant::Spinner if third.contains(point) => self.step_by(1.0, event),
            NumberInputVariant::Slider if first.contains(point) => {
                let value = self.value_at(first, point.x);
                self.set_value(value, event);
            }
            _ => {}
        }
        false
    }

    fn handle_control_message(
        &self,
        ctx: &mut ElementWidgetControlContext,
        name: &str,
        value: &PropValue<'_>,
    ) {
        let _ = value;
        if name == MSG_FOCUS && is_focusable(&self.base) {
            ctx.request_focus();
        }
    }

    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        self.control
            .handle_focus(&self.base, is_focusable(&self.base), event);
        false
    }
}

/// Register the number input styles: `field`, `spinner`, and `slider`.
pub(crate) fn register(host: &mut RatatuiUiHost, theme: &Arc<Theme>) {
    for (style, variant) in [
        ("field", NumberInputVariant::Field),
        ("spinner", NumberInputVariant::Spinner),
        ("slider", NumberInputVariant::Slider),
    ] {
        let theme = theme.clone();
        host.register(
            IFACE_NUMBER_INPUT,
            style,
            move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                NumberInput::new(id, iface, style, errors, theme.clone(), variant)
                    as Arc<dyn ElementWidget>
            },
        );
    }
}
