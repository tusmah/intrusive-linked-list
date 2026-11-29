use core::cell::Cell;
use core::marker::PhantomPinned;
use core::pin::Pin;
use core::ptr::NonNull;

/// A node owned by the caller and linked into an [`crate::IntrusiveList`].
///
/// Pin a node before linking it and keep it alive until it has been unlinked.
#[repr(C)]
pub struct Node<T> {
    pub(crate) previous: Cell<Option<NonNull<Self>>>,
    pub(crate) next: Cell<Option<NonNull<Self>>>,
    pub(crate) value: T,
    pub(crate) linked: Cell<bool>,
    _pin: PhantomPinned,
}

impl<T> Node<T> {
    /// Creates a detached node containing `value`.
    #[inline]
    pub const fn new(value: T) -> Self {
        Self {
            previous: Cell::new(None),
            next: Cell::new(None),
            value,
            linked: Cell::new(false),
            _pin: PhantomPinned,
        }
    }

    /// Returns a shared reference to the node's value.
    #[inline]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Returns whether the node is currently linked into a list.
    #[inline]
    pub const fn is_linked(&self) -> bool {
        self.linked.get()
    }

    /// Returns a non-null pointer suitable for list operations.
    ///
    /// The pointer must not be dereferenced unless the caller upholds the
    /// safety requirements of the operation receiving it.
    #[inline]
    pub fn as_non_null(self: Pin<&mut Self>) -> NonNull<Self> {
        // SAFETY: obtaining a raw pointer does not move or access the pinned node.
        NonNull::from(unsafe { self.get_unchecked_mut() })
    }

    /// Mutably accesses the value while the node is detached.
    ///
    /// # Safety
    ///
    /// The node must not be linked into any list for the duration of the
    /// returned mutable borrow, and no references to its value may remain
    /// outstanding.
    #[inline]
    pub unsafe fn value_mut_unlinked(&mut self) -> &mut T {
        debug_assert!(!self.linked.get());
        &mut self.value
    }
}

#[inline]
pub(crate) unsafe fn is_linked<T>(node: NonNull<Node<T>>) -> bool {
    // SAFETY: the caller guarantees that `node` points to a live node.
    unsafe { (*node.as_ptr()).linked.get() }
}

#[inline]
pub(crate) unsafe fn previous<T>(node: NonNull<Node<T>>) -> Option<NonNull<Node<T>>> {
    // SAFETY: the caller guarantees that `node` points to a live node.
    unsafe { (*node.as_ptr()).previous.get() }
}

#[inline]
pub(crate) unsafe fn next<T>(node: NonNull<Node<T>>) -> Option<NonNull<Node<T>>> {
    // SAFETY: the caller guarantees that `node` points to a live node.
    unsafe { (*node.as_ptr()).next.get() }
}

#[inline]
pub(crate) unsafe fn set_previous<T>(node: NonNull<Node<T>>, previous: Option<NonNull<Node<T>>>) {
    // SAFETY: the caller guarantees that `node` points to a live, pinned node.
    unsafe { (*node.as_ptr()).previous.set(previous) };
}

#[inline]
pub(crate) unsafe fn set_next<T>(node: NonNull<Node<T>>, next: Option<NonNull<Node<T>>>) {
    // SAFETY: the caller guarantees that `node` points to a live, pinned node.
    unsafe { (*node.as_ptr()).next.set(next) };
}

#[inline]
pub(crate) unsafe fn set_linked<T>(node: NonNull<Node<T>>, linked: bool) {
    // SAFETY: the caller guarantees that `node` points to a live, pinned node.
    unsafe { (*node.as_ptr()).linked.set(linked) };
}
