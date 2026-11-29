#![no_std]
#![forbid(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]

//! An allocation-free intrusive doubly linked list.
//!
//! The list stores pointers to caller-owned [`Node`] values. Nodes must stay
//! alive and pinned while linked. Pointer-based mutation is unsafe because
//! callers must uphold node lifetime and list-membership invariants.
//!
//! ```
//! use intrusive_linked_list::{IntrusiveList, Node};
//!
//! let mut first = Box::pin(Node::new(10));
//! let mut second = Box::pin(Node::new(20));
//! let first_ptr = first.as_mut().as_non_null();
//! let second_ptr = second.as_mut().as_non_null();
//! let mut list = IntrusiveList::new();
//!
//! // SAFETY: both pinned nodes outlive the list and are not linked elsewhere.
//! unsafe {
//!     list.push_back(first_ptr).unwrap();
//!     list.push_back(second_ptr).unwrap();
//! }
//! let mut values = list.iter().copied();
//! assert_eq!(values.next(), Some(10));
//! assert_eq!(values.next(), Some(20));
//! assert_eq!(values.next(), None);
//! ```

mod iter;
mod list;
mod node;

pub use iter::Iter;
pub use list::{IntrusiveList, ListError};
pub use node::Node;
