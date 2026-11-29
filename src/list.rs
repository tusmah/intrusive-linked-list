use crate::iter::Iter;
use crate::node::{Node, is_linked, next, previous, set_linked, set_next, set_previous};
use core::ptr::NonNull;

/// Errors returned by list insertion and removal operations.
#[derive(Debug, Eq, PartialEq)]
pub enum ListError {
    /// The node is already linked into a list.
    AlreadyLinked,
    /// The node is not linked into a list.
    NotLinked,
}

/// An allocation-free intrusive doubly linked list.
///
/// The list does not own its nodes. Its pointers remain valid only while
/// callers uphold the safety contracts on the unsafe mutation methods.
pub struct IntrusiveList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

impl<T> IntrusiveList<T> {
    /// Creates an empty list.
    #[inline]
    pub const fn new() -> Self {
        Self {
            head: None,
            tail: None,
            len: 0,
        }
    }

    /// Returns the number of nodes in the list.
    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the list is empty.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a reference to the first value, if present.
    #[inline]
    pub fn front(&self) -> Option<&T> {
        self.head.map(|node| {
            // SAFETY: unsafe insertion requires nodes to stay alive and pinned.
            unsafe { &node.as_ref().value }
        })
    }

    /// Returns a reference to the last value, if present.
    #[inline]
    pub fn back(&self) -> Option<&T> {
        self.tail.map(|node| {
            // SAFETY: unsafe insertion requires nodes to stay alive and pinned.
            unsafe { &node.as_ref().value }
        })
    }

    /// Returns an iterator over values from front to back.
    #[inline]
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            front: self.head,
            back: self.tail,
            remaining: self.len,
            _borrow: core::marker::PhantomData,
        }
    }

    /// Inserts a detached node at the front of the list.
    ///
    /// # Safety
    ///
    /// `node` must point to a live, pinned `Node<T>` that remains alive and
    /// pinned until it is removed or this list is cleared/dropped. It must not
    /// be linked into any list. The node may not be accessed through a mutable
    /// reference while linked, and no conflicting concurrent access may occur.
    #[inline]
    pub unsafe fn push_front(&mut self, node: NonNull<Node<T>>) -> Result<(), ListError> {
        // SAFETY: validity and pinning are guaranteed by the caller.
        if unsafe { is_linked(node) } {
            return Err(ListError::AlreadyLinked);
        }

        // SAFETY: caller guarantees this node is detached and valid.
        unsafe {
            set_previous(node, None);
            set_next(node, self.head);
            set_linked(node, true);
        }

        if let Some(old_head) = self.head {
            // SAFETY: the old head is a valid member under the list invariant.
            unsafe { set_previous(old_head, Some(node)) };
        } else {
            self.tail = Some(node);
        }

        self.head = Some(node);
        self.len += 1;
        Ok(())
    }

    /// Inserts a detached node at the back of the list.
    ///
    /// # Safety
    ///
    /// `node` must point to a live, pinned `Node<T>` that remains alive and
    /// pinned until it is removed or this list is cleared/dropped. It must not
    /// be linked into any list. The node may not be accessed through a mutable
    /// reference while linked, and no conflicting concurrent access may occur.
    #[inline]
    pub unsafe fn push_back(&mut self, node: NonNull<Node<T>>) -> Result<(), ListError> {
        // SAFETY: validity and pinning are guaranteed by the caller.
        if unsafe { is_linked(node) } {
            return Err(ListError::AlreadyLinked);
        }

        // SAFETY: caller guarantees this node is detached and valid.
        unsafe {
            set_previous(node, self.tail);
            set_next(node, None);
            set_linked(node, true);
        }

        if let Some(old_tail) = self.tail {
            // SAFETY: the old tail is a valid member under the list invariant.
            unsafe { set_next(old_tail, Some(node)) };
        } else {
            self.head = Some(node);
        }

        self.tail = Some(node);
        self.len += 1;
        Ok(())
    }

    /// Inserts a detached node immediately before `at`.
    ///
    /// # Safety
    ///
    /// `at` must point to a live node in this list. `node` must point to a
    /// distinct, live, pinned, detached node that remains alive and pinned
    /// until it is removed or this list is cleared/dropped. Neither node may
    /// be accessed through a mutable reference while linked, and no conflicting
    /// concurrent access may occur.
    #[inline]
    pub unsafe fn insert_before(
        &mut self,
        at: NonNull<Node<T>>,
        node: NonNull<Node<T>>,
    ) -> Result<(), ListError> {
        // SAFETY: caller guarantees both pointers are live.
        if unsafe { is_linked(node) } {
            return Err(ListError::AlreadyLinked);
        }
        // SAFETY: caller guarantees `at` points to a live node.
        if !unsafe { is_linked(at) } {
            return Err(ListError::NotLinked);
        }

        // SAFETY: caller guarantees `at` belongs to this list and `node` is detached.
        let old_previous = unsafe { previous(at) };
        unsafe {
            set_previous(node, old_previous);
            set_next(node, Some(at));
            set_linked(node, true);
            set_previous(at, Some(node));
        }

        if let Some(old_previous) = old_previous {
            // SAFETY: old_previous is the valid predecessor of `at`.
            unsafe { set_next(old_previous, Some(node)) };
        } else {
            self.head = Some(node);
        }

        self.len += 1;
        Ok(())
    }

    /// Inserts a detached node immediately after `at`.
    ///
    /// # Safety
    ///
    /// `at` must point to a live node in this list. `node` must point to a
    /// distinct, live, pinned, detached node that remains alive and pinned
    /// until it is removed or this list is cleared/dropped. Neither node may
    /// be accessed through a mutable reference while linked, and no conflicting
    /// concurrent access may occur.
    #[inline]
    pub unsafe fn insert_after(
        &mut self,
        at: NonNull<Node<T>>,
        node: NonNull<Node<T>>,
    ) -> Result<(), ListError> {
        // SAFETY: caller guarantees both pointers are live.
        if unsafe { is_linked(node) } {
            return Err(ListError::AlreadyLinked);
        }
        // SAFETY: caller guarantees `at` points to a live node.
        if !unsafe { is_linked(at) } {
            return Err(ListError::NotLinked);
        }

        // SAFETY: caller guarantees `at` belongs to this list and `node` is detached.
        let old_next = unsafe { next(at) };
        unsafe {
            set_previous(node, Some(at));
            set_next(node, old_next);
            set_linked(node, true);
            set_next(at, Some(node));
        }

        if let Some(old_next) = old_next {
            // SAFETY: old_next is the valid successor of `at`.
            unsafe { set_previous(old_next, Some(node)) };
        } else {
            self.tail = Some(node);
        }

        self.len += 1;
        Ok(())
    }

    /// Removes `node` from this list in constant time.
    ///
    /// # Safety
    ///
    /// `node` must point to a live node currently linked into this list. The
    /// node must not be accessed through another mutable reference or by a
    /// conflicting concurrent operation while this method runs.
    #[inline]
    pub unsafe fn remove(&mut self, node: NonNull<Node<T>>) -> Result<(), ListError> {
        // SAFETY: validity and membership are guaranteed by the caller.
        if !unsafe { is_linked(node) } {
            return Err(ListError::NotLinked);
        }

        // SAFETY: `node` points to a live member of this list.
        let old_previous = unsafe { previous(node) };
        // SAFETY: `node` points to a live member of this list.
        let old_next = unsafe { next(node) };

        if let Some(old_previous) = old_previous {
            // SAFETY: old_previous is the valid predecessor under the invariant.
            unsafe { set_next(old_previous, old_next) };
        } else {
            self.head = old_next;
        }

        if let Some(old_next) = old_next {
            // SAFETY: old_next is the valid successor under the invariant.
            unsafe { set_previous(old_next, old_previous) };
        } else {
            self.tail = old_previous;
        }

        // SAFETY: `node` is now detached from the list.
        unsafe {
            set_previous(node, None);
            set_next(node, None);
            set_linked(node, false);
        }
        self.len -= 1;
        Ok(())
    }

    /// Removes and returns the first node, if present.
    #[inline]
    pub fn pop_front(&mut self) -> Option<NonNull<Node<T>>> {
        let node = self.head?;
        // SAFETY: head is a valid member under the list invariant.
        unsafe { self.remove(node).expect("head must be linked") };
        Some(node)
    }

    /// Removes and returns the last node, if present.
    #[inline]
    pub fn pop_back(&mut self) -> Option<NonNull<Node<T>>> {
        let node = self.tail?;
        // SAFETY: tail is a valid member under the list invariant.
        unsafe { self.remove(node).expect("tail must be linked") };
        Some(node)
    }

    /// Removes every node and resets their links.
    pub fn clear(&mut self) {
        let mut current = self.head;
        while let Some(node) = current {
            // SAFETY: every node reachable from head is valid under the invariant.
            current = unsafe { next(node) };
            // SAFETY: node is a valid, pinned member of this list.
            unsafe {
                set_previous(node, None);
                set_next(node, None);
                set_linked(node, false);
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

impl<T> Default for IntrusiveList<T> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for IntrusiveList<T> {
    fn drop(&mut self) {
        self.clear();
    }
}
