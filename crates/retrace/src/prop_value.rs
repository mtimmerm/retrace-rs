//! Property values.
//!
//! [`PropValue`] is the dynamically typed value that is set on a control's properties
//! and reported back from its inputs.  It is shared by the control interfaces and the
//! [element protocol](crate::protocol), so that the same value type travels from a build
//! procedure all the way to the presenter.

/// A value that can be specified for a control's property, or reported as an input
/// value from a control.
///
/// `From` conversions exist for the natural Rust types, and `Option<T>` maps `None` to
/// [`Null`](Self::Null), so `node.set_prop("enabled", true.into())` and
/// `PropValue::from(Some(3.0))` both work.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum PropValue {
    /// No value / cleared.
    #[default]
    Null,
    /// A boolean.
    Bool(bool),
    /// A number.  All numeric values are floating point.
    Number(f64),
    /// A string.
    String(String),
}

impl PropValue {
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
    /// The string, if this is a `String`.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            PropValue::String(s) => Some(s),
            _ => None,
        }
    }
}

impl From<bool> for PropValue {
    #[inline]
    fn from(v: bool) -> Self {
        PropValue::Bool(v)
    }
}
impl From<f64> for PropValue {
    #[inline]
    fn from(v: f64) -> Self {
        PropValue::Number(v)
    }
}
impl From<f32> for PropValue {
    #[inline]
    fn from(v: f32) -> Self {
        PropValue::Number(v.into())
    }
}
impl From<i32> for PropValue {
    #[inline]
    fn from(v: i32) -> Self {
        PropValue::Number(v.into())
    }
}
impl From<u32> for PropValue {
    #[inline]
    fn from(v: u32) -> Self {
        PropValue::Number(v.into())
    }
}
impl From<&str> for PropValue {
    #[inline]
    fn from(v: &str) -> Self {
        PropValue::String(v.to_owned())
    }
}
impl From<String> for PropValue {
    #[inline]
    fn from(v: String) -> Self {
        PropValue::String(v)
    }
}
impl<T: Into<PropValue>> From<Option<T>> for PropValue {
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
        assert_eq!(PropValue::from("x"), PropValue::String("x".into()));
        assert_eq!(PropValue::from(None::<bool>), PropValue::Null);
        assert_eq!(PropValue::from(Some(1.5)), PropValue::Number(1.5));
        assert_eq!(PropValue::from("s").as_str(), Some("s"));
        assert!(PropValue::default().is_null());
    }
}
