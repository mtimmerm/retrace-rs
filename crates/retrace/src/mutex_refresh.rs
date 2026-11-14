//! State that a build procedure changes, and the refresh that has to follow.
//!
//! Most of a Retrace UI's state lives in its controls: an input knows its value, a
//! selection group what is selected.  A build procedure reads that state where it needs
//! it, and since the controls can be created in any order (the order in which they are
//! *rendered* is the order of their sites), it can always read a control before it
//! builds whatever depends on it.
//!
//! State that no control holds, like a count of clicks, has to be kept by the
//! application.  When the build procedure changes it, whatever was already built from
//! the old value is out of date, so the UI has to be built again.  [`refresh_lock`]
//! makes that automatic: it locks the state for the build, and if the build changes
//! it (through [`RefreshLock::as_changed`]), it asks for another build when it is
//! unlocked.

use std::ops::Deref;
use std::sync::Arc;

use parking_lot::{Mutex, MutexGuard};

use crate::core::BuildContext;

/// A lock on state that a build procedure reads and may change, which asks for the UI
/// to be built again if it was changed.  Acquire one with [`refresh_lock`].
///
/// The lock dereferences to the state for reading.  To change the state, get a mutable
/// reference with [`as_changed`](Self::as_changed), which marks it changed: when the
/// lock is dropped, the build context's refresh listener is fired, so that whatever
/// was built from the old state is built again.
pub struct RefreshLock<'a, T: ?Sized + 'a> {
    context: &'a Arc<dyn BuildContext>,
    guard: MutexGuard<'a, T>,
    changed: bool,
}

impl<'a, T: ?Sized + 'a> RefreshLock<'a, T> {
    /// Mark the state as changed and get a mutable reference to it.  When this lock is
    /// dropped, the refresh listener of its build context will be fired.
    #[inline]
    pub fn as_changed(&mut self) -> &mut T {
        self.changed = true;
        &mut self.guard
    }
}

impl<'a, T: ?Sized + 'a> Deref for RefreshLock<'a, T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<'a, T: ?Sized + 'a> Drop for RefreshLock<'a, T> {
    /// Ask for another build if the state was changed.  Refresh listeners only
    /// schedule the build, so this is safe while the state is still locked.
    #[inline]
    fn drop(&mut self) {
        if self.changed {
            self.context.refresh_listener().fire();
        }
    }
}

/// Lock `mutex` for a build procedure that runs in `context`.  The returned lock
/// dereferences to the state; change the state through [`RefreshLock::as_changed`], and
/// the UI will be built again when the lock is dropped.
pub fn refresh_lock<'a, T: ?Sized + 'a>(
    mutex: &'a Mutex<T>,
    context: &'a Arc<dyn BuildContext>,
) -> RefreshLock<'a, T> {
    RefreshLock {
        context,
        guard: mutex.lock(),
        changed: false,
    }
}
