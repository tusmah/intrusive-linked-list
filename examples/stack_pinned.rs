use core::pin::pin;
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut first = pin!(Node::new(10));
    let mut second = pin!(Node::new(20));
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: both stack-pinned nodes remain alive until after the list is dropped.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(second_ptr).unwrap();
    }

    assert_eq!(list.pop_front(), Some(first_ptr));
    assert_eq!(first.as_ref().value(), &10);
}
