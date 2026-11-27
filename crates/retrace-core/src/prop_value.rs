//! Property values.
//!
//! See the crate documentation for an overview.

/// A value that can be specified for a control's property, or reported as an input
/// value from a control.
///
/// Strings have two equivalent representations: [`Str`](Self::Str) borrows its text, so
/// that values can be passed around without allocating, and [`String`](Self::String)
/// owns it.  [`as_str`](Self::as_str) reads both and equality treats them alike.  Where
/// a value is stored, [`to_static`](Self::to_static), [`clone_static`](Self::clone_static),
/// [`set_value`](Self::set_value), or [`make_static`](Self::make_static) turns a `Str`
/// into a `String`, giving a `PropValue<'static>` that borrows nothing.
///
/// `From` conversions exist for the natural Rust types (`&str` borrows, and `(f64, f64)`
/// makes [`Coords`](Self::Coords)), and `Option<T>`
/// maps `None` to [`Null`](Self::Null), so `node.set_prop("enabled", true.into())` and
/// `PropValue::from(Some(3.0))` both work.
#[derive(Clone, Debug, Default)]
pub enum PropValue<'a> {
    /// No value / cleared.
    #[default]
    Null,
    /// A boolean.
    Bool(bool),
    /// A number.  All numeric values are floating point.
    Number(f64),
    /// A pair of coordinates, `(x, y)`.
    Coords((f64, f64)),
    /// An owned string.
    String(String),
    /// A borrowed string, equivalent to [`String`](Self::String).
    Str(&'a str),
}

impl<'a> PropValue<'a> {
    /// Is this the `Null` value?
    pub fn is_null(&self) -> bool {
        matches!(self, PropValue::Null)
    }
    /// The boolean, if this is a `Bool`.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            PropValue::Bool(b) => Some(*b),
            _ => None,
        }
    }
    /// The number, if this is a `Number`.
    pub fn as_number(&self) -> Option<f64> {
        match self {
            PropValue::Number(n) => Some(*n),
            _ => None,
        }
    }
    /// The coordinates, if this is a `Coords`.
    pub fn as_coords(&self) -> Option<(f64, f64)> {
        match self {
            PropValue::Coords(c) => Some(*c),
            _ => None,
        }
    }
    /// The string, if this is a `String` or a `Str`.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            PropValue::String(s) => Some(s),
            PropValue::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Make this value borrow nothing, by turning a `Str` into a `String` in place, and
    /// return it with a static lifetime.
    pub fn make_static(&mut self) -> &mut PropValue<'static> {
        if let PropValue::Str(s) = *self {
            *self = PropValue::String(s.to_owned());
        }
        // SAFETY: only the lifetime changes.  The value is no longer a `Str`, so it
        // borrows nothing and is valid as a `PropValue<'static>`; and anything written
        // through the returned reference is `'static`, which outlives `'a`, so it is
        // valid as a `PropValue<'a>` afterwards.
        unsafe { std::mem::transmute::<&mut PropValue<'a>, &mut PropValue<'static>>(self) }
    }

    /// Replace this value with a copy of `v`, turning a `Str` into a `String`.  An
    /// owned string already here is reused for string values.
    pub fn set_value(&mut self, v: &PropValue<'_>) {
        if let (PropValue::String(dst), Some(src)) = (&mut *self, v.as_str()) {
            dst.clear();
            dst.push_str(src);
        } else {
            *self = v.clone_static();
        }
    }

    /// A copy of this value that borrows nothing: like `clone`, but a `Str` becomes a
    /// `String`.
    pub fn clone_static(&self) -> PropValue<'static> {
        match self {
            PropValue::Null => PropValue::Null,
            PropValue::Bool(b) => PropValue::Bool(*b),
            PropValue::Number(n) => PropValue::Number(*n),
            PropValue::Coords(c) => PropValue::Coords(*c),
            PropValue::String(s) => PropValue::String(s.clone()),
            PropValue::Str(s) => PropValue::String((*s).to_owned()),
        }
    }

    /// A copy of this value that borrows its string, if it has one, from this value
    /// rather than copying it: a `String` becomes a `Str`.
    pub fn clone_ref<'b>(&'b self) -> PropValue<'b> {
        match self {
            PropValue::Null => PropValue::Null,
            PropValue::Bool(b) => PropValue::Bool(*b),
            PropValue::Number(n) => PropValue::Number(*n),
            PropValue::Coords(c) => PropValue::Coords(*c),
            PropValue::String(s) => PropValue::Str(s.as_str()),
            PropValue::Str(s) => PropValue::Str(s),
        }
    }

    /// This value, borrowing nothing: a `Str` becomes a `String` and everything else is
    /// moved.
    // Named for consistency with `make_static` and `clone_static`; it consumes the value
    // so that an owned string is moved rather than copied.
    #[allow(clippy::wrong_self_convention)]
    pub fn to_static(self) -> PropValue<'static> {
        match self {
            PropValue::Null => PropValue::Null,
            PropValue::Bool(b) => PropValue::Bool(b),
            PropValue::Number(n) => PropValue::Number(n),
            PropValue::Coords(c) => PropValue::Coords(c),
            PropValue::String(s) => PropValue::String(s),
            PropValue::Str(s) => PropValue::String(s.to_owned()),
        }
    }
}

/// `String` and `Str` values with the same text are equal.
impl PartialEq<PropValue<'_>> for PropValue<'_> {
    fn eq(&self, other: &PropValue<'_>) -> bool {
        match (self, other) {
            (PropValue::Null, PropValue::Null) => true,
            (PropValue::Bool(a), PropValue::Bool(b)) => a == b,
            (PropValue::Number(a), PropValue::Number(b)) => a == b,
            (PropValue::Coords(a), PropValue::Coords(b)) => a == b,
            _ => match (self.as_str(), other.as_str()) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            },
        }
    }
}

impl From<bool> for PropValue<'_> {
    #[inline]
    fn from(v: bool) -> Self {
        PropValue::Bool(v)
    }
}
impl From<f64> for PropValue<'_> {
    #[inline]
    fn from(v: f64) -> Self {
        PropValue::Number(v)
    }
}
impl From<f32> for PropValue<'_> {
    #[inline]
    fn from(v: f32) -> Self {
        PropValue::Number(v.into())
    }
}
impl From<i32> for PropValue<'_> {
    #[inline]
    fn from(v: i32) -> Self {
        PropValue::Number(v.into())
    }
}
impl From<u32> for PropValue<'_> {
    #[inline]
    fn from(v: u32) -> Self {
        PropValue::Number(v.into())
    }
}
impl From<(f64, f64)> for PropValue<'_> {
    #[inline]
    fn from(v: (f64, f64)) -> Self {
        PropValue::Coords(v)
    }
}
impl<'a> From<&'a str> for PropValue<'a> {
    #[inline]
    fn from(v: &'a str) -> Self {
        PropValue::Str(v)
    }
}
impl From<String> for PropValue<'_> {
    #[inline]
    fn from(v: String) -> Self {
        PropValue::String(v)
    }
}
impl<'a, T: Into<PropValue<'a>>> From<Option<T>> for PropValue<'a> {
    fn from(v: Option<T>) -> Self {
        v.map_or(PropValue::Null, Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_conversions() {
        assert_eq!(PropValue::from(true), PropValue::Bool(true));
        assert_eq!(PropValue::from(2), PropValue::Number(2.0));
        assert!(matches!(PropValue::from("x"), PropValue::Str("x")));
        assert_eq!(PropValue::from("x"), PropValue::String("x".into()));
        assert_eq!(PropValue::from(None::<bool>), PropValue::Null);
        assert_eq!(PropValue::from(Some(1.5)), PropValue::Number(1.5));
        assert_eq!(PropValue::from("s").as_str(), Some("s"));
        assert_eq!(PropValue::String("s".into()).as_str(), Some("s"));
        assert_ne!(PropValue::from("1"), PropValue::from(1));
        assert_eq!(PropValue::from((1.0, 2.0)), PropValue::Coords((1.0, 2.0)));
        assert_eq!(PropValue::from((1.0, 2.0)).as_coords(), Some((1.0, 2.0)));
        assert_ne!(PropValue::from((1.0, 2.0)), PropValue::from((2.0, 1.0)));
        assert_eq!(PropValue::from(1).as_coords(), None);
        assert!(PropValue::default().is_null());
    }

    #[test]
    fn borrowed_copies() {
        let owned = PropValue::String(String::from("text"));
        assert!(matches!(owned.clone_ref(), PropValue::Str("text")));
        assert!(matches!(
            PropValue::from("s").clone_ref(),
            PropValue::Str("s")
        ));
        assert_eq!(PropValue::from(2).clone_ref(), PropValue::Number(2.0));
        assert_eq!(
            PropValue::from((1.0, 2.0)).clone_ref(),
            PropValue::Coords((1.0, 2.0))
        );
        assert!(PropValue::Null.clone_ref().is_null());
    }

    #[test]
    fn static_conversions() {
        let text = String::from("borrowed");
        let borrowed = PropValue::from(text.as_str());

        assert!(matches!(borrowed.clone_static(), PropValue::String(_)));
        assert_eq!(borrowed.clone_static(), borrowed);
        assert!(matches!(borrowed.clone().to_static(), PropValue::String(_)));
        assert!(matches!(
            PropValue::from(true).to_static(),
            PropValue::Bool(true)
        ));

        let mut value = PropValue::from(text.as_str());
        let fixed: &mut PropValue<'static> = value.make_static();
        assert!(matches!(fixed, PropValue::String(_)));
        assert_eq!(fixed.as_str(), Some("borrowed"));

        let mut target = PropValue::String(String::from("old"));
        target.set_value(&PropValue::from("new"));
        assert!(matches!(&target, PropValue::String(s) if s == "new"));
        target.set_value(&PropValue::from(2));
        assert_eq!(target, PropValue::Number(2.0));
        target.set_value(&PropValue::from((3.0, 4.0)));
        assert_eq!(target, PropValue::Coords((3.0, 4.0)));
        target.set_value(&PropValue::from("again"));
        assert!(matches!(&target, PropValue::String(s) if s == "again"));
    }
}
