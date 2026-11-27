//! Utilities for dispatching and waiting for events
use bytemuck::{TransparentWrapper, TransparentWrapperAlloc};
use parking_lot::{Mutex, RwLock, lock_api::RawRwLock};
use std::{
    ops::{Deref, DerefMut},
    sync::{Arc, Weak},
};

use crate::inerts::InertCallback;

/// A target for event dispatch.
/// An `Arc<dyn Listener>` can be registered with an observable
/// to receive events.
/// The `is_connected()` method can be called to determine if
/// the listener is still connected. Disconnected listeners
/// must consume minimal resources.
pub trait Listener: Send + Sync {
    /// Send the event that the listener is waiting for
    fn fire(&self);
    /// Determine whether or not the listener is still connected.
    /// If this returns `false`, the listener is not "connected", and
    /// no longer needs to receive events.  Once disconnected, a
    /// Listener will never become connected again.
    fn is_connected(&self) -> bool;
}

/// The inert listener: an [`InertCallback`] does nothing when fired, and is never
/// connected.
impl Listener for InertCallback {
    fn fire(&self) {}

    fn is_connected(&self) -> bool {
        false
    }
}

/// An implementation of this trait represents a possibly recurring event
/// that can be waited for.
///
/// Typical use:
/// 1. call `add_wait` to make sure you catch the next event
/// 2. process the previous event, if any
/// 3. wait for `fire()`
///
/// This makes sure that no event will be missed.
pub trait Waitable {
    /// Add a listener that will be fired on the next occurrence of the
    /// event.  This method waits ONLY FOR ONE OCCURRENCE. Once the listener
    /// is fired, it will be forgotten.  Listeners will eventually be dropped
    /// after they become disconnected, so they do not need to be removed.
    fn add_wait(&self, listener: &Arc<dyn Listener>);
}

struct WaitListState {
    listeners: Vec<Arc<dyn Listener>>,
    gc_wpos: usize,
    gc_rpos: usize,
    is_shutdown: bool,
}

/// A standard implementation of [`Waitable`].
/// This stores a list of listeners, and fires and forgets them on demand.
/// An efficient garbage collection process limits the number of disconnected
/// listeners that will be remembered.
pub struct WaitList {
    state: Mutex<WaitListState>,
}
impl Default for WaitList {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for WaitList {
    fn drop(&mut self) {
        self.shutdown(false);
    }
}
impl WaitList {
    /// Create a new WaitList
    pub fn new() -> Self {
        WaitList {
            state: Mutex::new(WaitListState {
                listeners: Vec::new(),
                gc_rpos: 0,
                gc_wpos: 0,
                is_shutdown: false,
            }),
        }
    }
    /// Fire and forget all the registered listeners
    pub fn fire(&self) {
        loop {
            let l = {
                let mut st = self.state.lock();
                if st.gc_rpos >= st.listeners.len() {
                    let w = st.gc_wpos;
                    st.listeners.truncate(w);
                    st.gc_rpos = 0;
                    st.gc_wpos = 0;
                }
                st.listeners.pop()
            };
            match l {
                Some(l) => l,
                None => break,
            }
            .fire();
        }
    }
    /// Shut down this wait list, forgetting all the registered listners.
    /// Subsequent calls to `fire` will have no effect.
    pub fn shutdown(&self, fire_listeners: bool) {
        if fire_listeners {
            self.fire();
        }
        let mut st = self.state.lock();
        st.is_shutdown = true;
        st.gc_rpos = 0;
        st.gc_wpos = 0;
        st.listeners = Vec::new()
    }
}

impl Waitable for WaitList {
    fn add_wait(&self, listener: &Arc<dyn Listener>) {
        if !listener.is_connected() {
            return;
        }
        let mut st = self.state.lock();
        if st.is_shutdown || st.listeners.iter().any(|l| Arc::ptr_eq(l, listener)) {
            return;
        }
        if st.gc_wpos < st.gc_rpos {
            let pos = st.gc_wpos;
            st.gc_wpos = pos + 1;
            st.listeners[pos] = listener.clone();
            return;
        }
        st.listeners.push(listener.clone());
        for _ in 0..2 {
            let sz = st.listeners.len();
            if sz < 4 {
                break;
            }
            let r = st.gc_rpos;
            let w = st.gc_wpos;
            if r >= sz {
                st.listeners.truncate(w);
                st.gc_rpos = 0;
                st.gc_wpos = 0;
            } else if !st.listeners[r].is_connected() {
                st.gc_rpos = r + 1;
            } else if w >= r {
                st.gc_rpos = r + 1;
                st.gc_wpos = r + 1;
            } else {
                st.listeners[w] = st.listeners[r].clone();
                st.gc_rpos = r + 1;
                st.gc_wpos = w + 1;
            }
        }
    }
}

/// A read access guard with a dynamic drop listener
/// It provides access via its DeRef implementation to a given reference
/// When dropped it calls the provided listener.  It is guaranteed that
/// None of the references it provides will have lifetimes longer than
/// the object, so even though it requires a static reference, you
/// can use unsafe to provide any reference that is guaranteed to live
/// until the drop listener is fired.
pub struct ReadGuard<T: ?Sized + 'static> {
    target: &'static T,
    drop_listener: Arc<dyn Listener>,
}

impl<T: ?Sized + 'static> ReadGuard<T> {
    /// Create a new ReadGuard
    /// Note that even thugh `target` is `'static`, it is safe to
    /// unsafely provide any reference that is guaranteed to live until
    /// the given listener is fired.
    pub fn new(target: &'static T, drop_listener: Arc<dyn Listener>) -> Self {
        ReadGuard {
            target,
            drop_listener,
        }
    }
}

impl<T: ?Sized> Drop for ReadGuard<T> {
    fn drop(&mut self) {
        self.drop_listener.fire();
    }
}

impl<T: ?Sized + 'static> Deref for ReadGuard<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.target
    }
}

/// Dyn-compatible observable data.
/// Data is accessed with the [`lock_read`](Self::lock_read) method, that can
/// automatically register a [`Listener`] to be fired when
/// the data is changed.
/// An observable is always shared in an [`Arc`], so it is `Send + Sync`.
pub trait Observable<T: ?Sized + 'static>: Waitable + Send + Sync {
    /// Get access to the observable data.  If a listener is provided, then
    /// it will be registered to be fired when the observed data changes.
    fn lock_read(&self, listener: Option<&Arc<dyn Listener>>) -> ReadGuard<T>;
}

/// A protected [`Observable`] that allows multiple simultaneous
/// readers or a single writer.  Must be owned by an [`Arc`]
///
/// It is `Sync` exactly when `T: Send + Sync`, like [`RwLock`], since
/// read guards share `&T` among threads and the write guard hands out `&mut T`.
pub struct RwObservable<T: ?Sized + 'static> {
    wait_list: WaitList,
    /// The `Arc` that owns this observable, for the drop listeners of its read guards.
    this: Weak<Self>,
    inner: RwLock<T>,
}

/// Write guard returned by [`RwObservable`]
pub struct RwObservableWriteGuard<T: 'static> {
    observable: Arc<RwObservable<T>>,
}

impl<T> Drop for RwObservableWriteGuard<T> {
    fn drop(&mut self) {
        // SAFETY: a write guard is only created by `lock_change`, after it takes
        // the exclusive lock, and this releases that lock exactly once. Unlocking
        // from another thread is allowed by parking_lot's raw lock.
        unsafe {
            self.observable.inner.raw().unlock_exclusive();
        }
        // After unlocking, so that the listeners can read the new value.
        self.observable.wait_list.fire();
    }
}

impl<T: 'static> Deref for RwObservableWriteGuard<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        // SAFETY: this guard holds the exclusive lock until it is dropped, and the
        // returned borrow can't outlive the guard.
        unsafe {
            let ptr = self.observable.inner.data_ptr();
            &*ptr
        }
    }
}

impl<T: 'static> DerefMut for RwObservableWriteGuard<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: this guard holds the exclusive lock until it is dropped, and the
        // `&mut self` borrow makes the returned reference unique.
        unsafe {
            let ptr = self.observable.inner.data_ptr();
            &mut *ptr
        }
    }
}

impl<T: Send + Sync + 'static> RwObservable<T> {
    /// Create a new RwObservable
    pub fn new(val: T) -> Arc<Self> {
        Arc::new_cyclic(|this| RwObservable {
            wait_list: WaitList::new(),
            this: this.clone(),
            inner: RwLock::new(val),
        })
    }
    /// Get mutable access to the observable data.
    /// All listeners waiting for a change will be fired when the returned
    /// guard is dropped.
    pub fn lock_change(&self) -> RwObservableWriteGuard<T> {
        let observable = self.arc();
        // SAFETY: the exclusive lock taken here is owned by the returned guard,
        // which releases it in `drop`.
        unsafe {
            self.inner.raw().lock_exclusive();
        }
        RwObservableWriteGuard { observable }
    }

    /// The `Arc` that owns this observable.
    fn arc(&self) -> Arc<Self> {
        // An `RwObservable` only exists in the `Arc` that `new` made, which is alive
        // while it is borrowed.
        self.this
            .upgrade()
            .expect("an RwObservable is alive while it is borrowed")
    }
}

#[repr(transparent)]
#[derive(TransparentWrapper)]
struct ReadGuardWrapper<T>(T);
/// The drop listener of a [`ReadGuard`] from [`RwObservable::lock_read`].
/// Firing it releases the shared lock that `lock_read` took.
impl<T: Send + Sync + 'static> Listener for ReadGuardWrapper<RwObservable<T>> {
    fn fire(&self) {
        // SAFETY: this wrapper is only created by `lock_read`, after it takes a
        // shared lock, and it is only reachable through the `ReadGuard`, which
        // fires it exactly once, when it is dropped.
        unsafe {
            self.0.inner.raw().unlock_shared();
        }
    }

    fn is_connected(&self) -> bool {
        true
    }
}

impl<T: 'static> Waitable for RwObservable<T> {
    fn add_wait(&self, listener: &Arc<dyn Listener>) {
        self.wait_list.add_wait(listener);
    }
}

impl<T: Send + Sync + 'static> Observable<T> for RwObservable<T> {
    fn lock_read(&self, listener: Option<&Arc<dyn Listener>>) -> ReadGuard<T> {
        if let Some(l) = listener {
            self.wait_list.add_wait(l);
        }
        let this = self.arc();
        // SAFETY: the shared lock taken here is held until the guard's drop
        // listener fires, so the data is valid and unaliased by writers for as
        // long as the `ReadGuard` lives, as `ReadGuard::new` requires. The drop
        // listener also keeps this `Arc`, and thus the data, alive.
        unsafe {
            self.inner.raw().lock_shared();
            let data_ptr = self.inner.data_ptr();
            // The guard's drop listener is this observable, wrapped so that firing it
            // releases the shared lock taken above.
            let drop_listener: Arc<dyn Listener> = ReadGuardWrapper::wrap_arc(this);
            ReadGuard::new(&*data_ptr, drop_listener)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Counts the times it is fired.
    #[derive(Default)]
    struct Counter(AtomicUsize);
    impl Listener for Counter {
        fn fire(&self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
        fn is_connected(&self) -> bool {
            true
        }
    }

    #[test]
    fn a_change_fires_the_readers_listeners_once() {
        let observable = RwObservable::new(1);
        let counter = Arc::new(Counter::default());
        let listener: Arc<dyn Listener> = counter.clone();

        assert_eq!(*observable.lock_read(Some(&listener)), 1);
        assert_eq!(counter.0.load(Ordering::Relaxed), 0);

        *observable.lock_change() = 2;
        assert_eq!(counter.0.load(Ordering::Relaxed), 1);
        assert_eq!(*observable.lock_read(None), 2);

        // Each wait is for one change only.
        *observable.lock_change() = 3;
        assert_eq!(counter.0.load(Ordering::Relaxed), 1);
    }
}
