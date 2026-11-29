use crate::list::IntrusiveList;
use crate::node::{Node, next, previous};
use core::marker::PhantomData;
use core::ptr::NonNull;

/// An iterator over the values in an [`IntrusiveList`].
pub struct Iter<'a, T> {
    pub(crate) front: Option<NonNull<Node<T>>>,
    pub(crate) back: Option<NonNull<Node<T>>>,
    pub(crate) remaining: usize,
    pub(crate) _borrow: PhantomData<&'a IntrusiveList<T>>,
}

impl<'a, T: 'a> Iterator for Iter<'a, T> {
    type Item = &'a T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.front?;
        // SAFETY: the list's shared borrow and its invariants keep nodes alive and unchanged.
        self.front = unsafe { next(node) };
        self.remaining -= 1;
        // SAFETY: the shared list borrow prevents safe mutation of linked values.
        Some(unsafe { &(*node.as_ptr()).value })
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<'a, T: 'a> DoubleEndedIterator for Iter<'a, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.back?;
        // SAFETY: the list's shared borrow and its invariants keep nodes alive and unchanged.
        self.back = unsafe { previous(node) };
        self.remaining -= 1;
        // SAFETY: the shared list borrow prevents safe mutation of linked values.
        Some(unsafe { &(*node.as_ptr()).value })
    }
}

impl<'a, T: 'a> ExactSizeIterator for Iter<'a, T> {}

impl<'a, T: 'a> core::iter::FusedIterator for Iter<'a, T> {}
