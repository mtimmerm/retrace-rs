//! Run-time interface discovery.
//!
//! The Retrace core is independent of any particular UI presentation system, but
//! nodes that target a specific presenter need presenter-specific services: a place
//! to write text, a channel to create elements on, a way to request a refresh, and
//! so on.  These services are exposed through a small "query interface" protocol
//! rather than through the static type of the context objects, so that presenters
//! and node libraries can be developed independently.
//!
//! The protocol has three parts:
//!
//! - An interface is identified purely by its type, normally a trait object type such
//!   as `dyn TextContentSink`.  [`InterfaceKey<T>`] is the type-level name through
//!   which consumers ask for an interface: `InterfaceKey::<dyn Trait>::get(&obj)`.
//! - [`FlexObject`] is implemented by objects that can expose interfaces.  Instead of
//!   returning an erased value, a provider is handed an [`InterfaceRequest`] describing
//!   the interface being asked for, and fills it in if it can.  This is the same
//!   "provide/request" shape as the standard library's `core::error::Request`, and it
//!   is what allows a borrowed `&T`/`&mut T` to be returned through a type-erased,
//!   object-safe method without allocation.
//! - [`ErrorReporter`] is the injected dependency used to report errors that the
//!   framework catches and consumes rather than propagating.
//!
//! # Shared and exclusive access
//!
//! Some interfaces are long-lived, shared services (for example the interfaces of a
//! build context, which is shared by every node in a subtree); these are provided by
//! shared reference through [`FlexObject::provide`] and obtained with
//! [`InterfaceKey::get`].  Others are transient *sinks* that a node writes into during
//! `complete` or `render`; these are provided by exclusive reference through
//! [`FlexObject::provide_mut`] and obtained with [`InterfaceKey::get_mut`].  An object
//! decides which kind of access each of its interfaces needs; a consumer must ask the
//! matching way.

use std::any::TypeId;
use std::error::Error;
use std::fmt;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

/// The type-level name of an interface that a [`FlexObject`] may expose.
///
/// An interface is identified by its type `T`, usually a trait object type like
/// `dyn TextContentSink`.  `InterfaceKey<T>` has no values; it exists so that the type
/// can be named at the point of a query:
///
/// ```
/// use retrace::flex::{FlexObject, InterfaceKey};
///
/// pub trait Greeter { fn greet(&self) -> String; }
///
/// fn greet_if_possible(obj: &dyn FlexObject) -> Option<String> {
///     InterfaceKey::<dyn Greeter>::get(obj).map(|g| g.greet())
/// }
/// ```
///
/// Because the type is the identity, two different purposes that happen to need the
/// same trait should each get their own trait (or a newtype wrapper) so that they are
/// distinct interfaces.
pub struct InterfaceKey<T: ?Sized + 'static> {
    // Uninstantiable: there is no constructor, so an `InterfaceKey` is only ever used
    // as a type.
    _marker: PhantomData<fn() -> PhantomData<T>>,
}

impl<T: ?Sized + 'static> InterfaceKey<T> {
    /// Attempt to get a shared reference to the interface `T` from `obj`.
    ///
    /// Returns `None` if `obj` does not provide the interface through
    /// [`FlexObject::provide`].  The returned reference borrows `obj`; per the
    /// [`FlexObject`] contract it refers to the same underlying object every time it is
    /// requested from the same provider.
    pub fn get<'a, F: FlexObject + ?Sized>(obj: &'a F) -> Option<&'a T> {
        let mut slot: Option<&'a T> = None;
        obj.provide(&mut InterfaceRequest::shared(&mut slot));
        slot
    }

    /// Attempt to get an exclusive reference to the interface `T` from `obj`.
    ///
    /// Returns `None` if `obj` does not provide the interface through
    /// [`FlexObject::provide_mut`].  This is the form used for sinks that a node writes
    /// into during `complete` or `render`.
    pub fn get_mut<'a, F: FlexObject + ?Sized>(obj: &'a mut F) -> Option<&'a mut T> {
        let mut slot: Option<&'a mut T> = None;
        obj.provide_mut(&mut InterfaceRequest::exclusive(&mut slot));
        slot
    }
}

impl<T: ?Sized + 'static> fmt::Debug for InterfaceKey<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "InterfaceKey<{}>", std::any::type_name::<T>())
    }
}

/// A `FlexObject` can expose interfaces that are discovered at run time.
///
/// Implementors override [`provide`](Self::provide) and/or
/// [`provide_mut`](Self::provide_mut) and call the matching `provide*` method on the
/// request for each interface they offer, naming the interface type explicitly.  The
/// request ignores interfaces it did not ask for, so an implementation can simply offer
/// everything it has:
///
/// ```
/// use retrace::flex::{FlexObject, InterfaceKey, InterfaceRequest};
///
/// pub trait TextSink { fn write(&mut self, text: &str); }
///
/// struct Buffer(String);
/// impl TextSink for Buffer {
///     fn write(&mut self, text: &str) { self.0.push_str(text); }
/// }
///
/// impl FlexObject for Buffer {
///     fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
///         request.provide_mut::<dyn TextSink>(self);
///     }
/// }
///
/// let mut buf = Buffer(String::new());
/// InterfaceKey::<dyn TextSink>::get_mut(&mut buf).unwrap().write("hi");
/// assert_eq!(buf.0, "hi");
/// ```
///
/// The same interface object should be provided for every request for the same
/// interface, so that consumers may cache it.  The lifetime of a provided interface is
/// the lifetime of the borrow of the provider.
pub trait FlexObject {
    /// Offer interfaces that can be provided by shared reference.
    ///
    /// Called by [`InterfaceKey::get`].  The default implementation provides nothing.
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        let _ = request;
    }

    /// Offer interfaces that can be provided by exclusive reference.
    ///
    /// Called by [`InterfaceKey::get_mut`].  The default implementation provides nothing.
    /// Note that this is *not* consulted by [`InterfaceKey::get`]; an object that offers
    /// an interface only here must be queried with `get_mut`.
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        let _ = request;
    }
}

/// The empty `FlexObject`: provides no interfaces.  Useful as a render target or
/// context in tests and for nodes that need nothing from their environment.
impl FlexObject for () {}

/// A shared `FlexObject` can be queried through the `Rc`.  Only shared interfaces are
/// available this way, because an `Rc` cannot hand out exclusive access.
impl<F: FlexObject + ?Sized> FlexObject for Rc<F> {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        (**self).provide(request);
    }
}

/// As for `Rc`: shared interfaces only.
impl<F: FlexObject + ?Sized> FlexObject for Arc<F> {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        (**self).provide(request);
    }
}

impl<F: FlexObject + ?Sized> FlexObject for Box<F> {
    fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
        (**self).provide(request);
    }
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        (**self).provide_mut(request);
    }
}

/// The type-erased output slot of an [`InterfaceRequest`].
///
/// Exactly two families of types implement this: `Option<&'a T>` (shared requests) and
/// `Option<&'a mut T>` (exclusive requests).  The request records `TypeId::of::<T>()`
/// and which family was used, which is what makes the pointer cast in
/// [`InterfaceRequest::slot_mut`] sound.
trait Slot<'a> {}
impl<'a, T: ?Sized + 'static> Slot<'a> for Option<&'a T> {}
impl<'a, T: ?Sized + 'static> Slot<'a> for Option<&'a mut T> {}

/// A request for one interface, passed to [`FlexObject::provide`] or
/// [`FlexObject::provide_mut`].
///
/// A provider answers the request by calling [`provide`](Self::provide),
/// [`provide_mut`](Self::provide_mut), or [`provide_with`](Self::provide_with) for each
/// interface it has, naming the interface type as the type parameter (for example
/// `request.provide::<dyn Trait>(self)`).  Calls for interfaces the request is not
/// asking for are ignored, and once the request has been satisfied further calls are
/// ignored as well.  [`wants`](Self::wants) can be used to avoid constructing an
/// interface that will not be used.
///
/// `'a` is the lifetime of the borrow of the provider, and is the lifetime that provided
/// references must have.  `'r` is the lifetime of the request itself.
pub struct InterfaceRequest<'a, 'r> {
    /// `TypeId` of the requested interface type `T`.
    type_id: TypeId,
    /// `true` if the slot is an `Option<&'a mut T>`, `false` if it is an `Option<&'a T>`.
    exclusive: bool,
    /// Set once the slot has been filled.
    filled: bool,
    /// The erased output slot.  See [`Slot`].
    slot: &'r mut (dyn Slot<'a> + 'a),
}

impl<'a, 'r> InterfaceRequest<'a, 'r> {
    /// Create a request that will store a shared reference into `slot`.
    fn shared<T: ?Sized + 'static>(slot: &'r mut Option<&'a T>) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            exclusive: false,
            filled: false,
            slot,
        }
    }

    /// Create a request that will store an exclusive reference into `slot`.
    fn exclusive<T: ?Sized + 'static>(slot: &'r mut Option<&'a mut T>) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            exclusive: true,
            filled: false,
            slot,
        }
    }

    /// Is this request asking for the interface `T`, and still unsatisfied?
    ///
    /// This is true for both shared and exclusive requests for `T`; use
    /// [`wants_exclusive`](Self::wants_exclusive) to distinguish them.
    pub fn wants<T: ?Sized + 'static>(&self) -> bool {
        !self.filled && self.type_id == TypeId::of::<T>()
    }

    /// Does this request require exclusive (`&mut`) access to the interface?
    ///
    /// A shared value passed to [`provide`](Self::provide) cannot satisfy an exclusive
    /// request and is ignored.
    pub fn wants_exclusive(&self) -> bool {
        self.exclusive
    }

    /// Reinterpret the erased slot as the concrete `Option<&'a T>` or `Option<&'a mut T>`
    /// it was created from.
    ///
    /// # Safety
    ///
    /// `S` must be exactly the slot type the request was created with, i.e. the caller
    /// must have checked that `TypeId::of::<T>()` equals `self.type_id` and that
    /// `S` is `Option<&'a mut T>` if `self.exclusive` and `Option<&'a T>` otherwise.
    unsafe fn slot_mut<S: Slot<'a>>(&mut self) -> &mut S {
        let erased: *mut (dyn Slot<'a> + 'a) = &mut *self.slot;
        // SAFETY: the caller guarantees `S` is the concrete type behind the erased
        // pointer (see the constructors and `Slot`), and the borrow of `self.slot` keeps
        // the storage alive and exclusively borrowed while the result is in use.
        unsafe { &mut *(erased as *mut S) }
    }

    /// Provide the interface `T` by shared reference.
    ///
    /// Satisfies a request for `T` made through [`InterfaceKey::get`].  Ignored if the
    /// request is for a different interface, is exclusive, or has already been
    /// satisfied.  Returns `self` so that provisions can be chained.
    ///
    /// `T` is normally a trait object type and must be named explicitly, as in
    /// `request.provide::<dyn Trait>(self)`; otherwise it would be inferred as the
    /// concrete type of the value.
    pub fn provide<T: ?Sized + 'static>(&mut self, value: &'a T) -> &mut Self {
        if self.wants::<T>() && !self.exclusive {
            // SAFETY: `wants` checked the type id and `!exclusive` means the slot is an
            // `Option<&'a T>`.
            let slot: &mut Option<&'a T> = unsafe { self.slot_mut() };
            *slot = Some(value);
            self.filled = true;
        }
        self
    }

    /// Provide the interface `T` by exclusive reference.
    ///
    /// Satisfies a request for `T` made through either [`InterfaceKey::get_mut`] or
    /// [`InterfaceKey::get`] (an exclusive reference can always serve a shared request).
    /// Ignored if the request is for a different interface or has already been
    /// satisfied.  As with [`provide`](Self::provide), `T` must be named explicitly.
    pub fn provide_mut<T: ?Sized + 'static>(&mut self, value: &'a mut T) -> &mut Self {
        if self.wants::<T>() {
            if self.exclusive {
                // SAFETY: `wants` checked the type id and `exclusive` means the slot is
                // an `Option<&'a mut T>`.
                let slot: &mut Option<&'a mut T> = unsafe { self.slot_mut() };
                *slot = Some(value);
            } else {
                let shared: &'a T = value;
                // SAFETY: `wants` checked the type id and `!exclusive` means the slot is
                // an `Option<&'a T>`.
                let slot: &mut Option<&'a T> = unsafe { self.slot_mut() };
                *slot = Some(shared);
            }
            self.filled = true;
        }
        self
    }

    /// Provide the interface `T` by shared reference, computing it only if wanted.
    ///
    /// Equivalent to [`provide`](Self::provide) but avoids evaluating `make` when the
    /// request is for something else.
    pub fn provide_with<T: ?Sized + 'static>(&mut self, make: impl FnOnce() -> &'a T) -> &mut Self {
        if self.wants::<T>() && !self.exclusive {
            self.provide::<T>(make());
        }
        self
    }
}

impl fmt::Debug for InterfaceRequest<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InterfaceRequest")
            .field("type_id", &self.type_id)
            .field("exclusive", &self.exclusive)
            .field("filled", &self.filled)
            .finish()
    }
}

/// An object that can be used to report errors.
///
/// This is typically an injected dependency that is called when the framework catches
/// an error and consumes it rather than propagating it, for example when a component's
/// build procedure fails.  Any `Fn(&str, &dyn Error)` closure that is `Send + Sync` is
/// an `ErrorReporter`.  Reporters are shared across threads, so the trait requires
/// `Send + Sync`.
pub trait ErrorReporter: Send + Sync {
    /// Report an error.
    ///
    /// * `context_message` describes the context in which the error occurred.
    /// * `error` is the error itself.
    fn report(&self, context_message: &str, error: &dyn Error);
}

impl<F> ErrorReporter for F
where
    F: Fn(&str, &dyn Error) + Send + Sync,
{
    fn report(&self, context_message: &str, error: &dyn Error) {
        self(context_message, error)
    }
}

/// The inert error reporter: `()` discards errors.
impl ErrorReporter for () {
    fn report(&self, context_message: &str, error: &dyn Error) {
        let _ = (context_message, error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    trait Named {
        fn name(&self) -> &str;
    }
    trait Counter {
        fn bump(&mut self) -> u32;
    }

    struct Thing {
        name: String,
        count: u32,
    }
    impl Named for Thing {
        fn name(&self) -> &str {
            &self.name
        }
    }
    impl Counter for Thing {
        fn bump(&mut self) -> u32 {
            self.count += 1;
            self.count
        }
    }
    impl FlexObject for Thing {
        fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
            request.provide::<dyn Named>(self);
        }
        fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
            request.provide_mut::<dyn Counter>(self);
        }
    }

    #[test]
    fn shared_and_exclusive_requests() {
        let mut t = Thing {
            name: "thing".into(),
            count: 0,
        };
        assert_eq!(InterfaceKey::<dyn Named>::get(&t).unwrap().name(), "thing");
        assert!(InterfaceKey::<String>::get(&t).is_none());
        // Counter is only offered exclusively.
        assert!(InterfaceKey::<dyn Counter>::get(&t).is_none());
        assert_eq!(
            InterfaceKey::<dyn Counter>::get_mut(&mut t).unwrap().bump(),
            1
        );
        assert_eq!(
            InterfaceKey::<dyn Counter>::get_mut(&mut t).unwrap().bump(),
            2
        );
        // Named is only offered by shared reference, so an exclusive request fails.
        assert!(InterfaceKey::<dyn Named>::get_mut(&mut t).is_none());
    }

    struct Both(Thing);
    impl FlexObject for Both {
        fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
            // An exclusive provision serves shared requests too, when asked through
            // provide_mut.
            request.provide_mut::<dyn Named>(&mut self.0);
        }
        fn provide<'a>(&'a self, request: &mut InterfaceRequest<'a, '_>) {
            request.provide_with::<dyn Named>(|| &self.0);
        }
    }

    #[test]
    fn exclusive_provision_serves_shared_slot() {
        let mut b = Both(Thing {
            name: "b".into(),
            count: 0,
        });
        assert_eq!(InterfaceKey::<dyn Named>::get(&b).unwrap().name(), "b");
        assert_eq!(
            InterfaceKey::<dyn Named>::get_mut(&mut b).unwrap().name(),
            "b"
        );
        let rc: Rc<dyn FlexObject> = Rc::new(Both(Thing {
            name: "rc".into(),
            count: 0,
        }));
        assert_eq!(InterfaceKey::<dyn Named>::get(&rc).unwrap().name(), "rc");
    }

    #[test]
    fn closure_error_reporter() {
        use std::sync::Mutex;
        let log = Mutex::new(Vec::new());
        let reporter = |ctx: &str, e: &dyn Error| log.lock().unwrap().push(format!("{ctx}: {e}"));
        let err = std::io::Error::other("boom");
        (&reporter as &dyn ErrorReporter).report("building", &err);
        assert_eq!(log.lock().unwrap().as_slice(), ["building: boom"]);
    }
}
