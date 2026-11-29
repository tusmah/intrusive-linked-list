use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut first = Box::pin(Node::new(10));
    let mut middle = Box::pin(Node::new(20));
    let mut last = Box::pin(Node::new(30));
    let first_ptr = first.as_mut().as_non_null();
    let middle_ptr = middle.as_mut().as_non_null();
    let last_ptr = last.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: pinned boxes outlive the list, and nodes are inserted once.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(middle_ptr).unwrap();
        list.push_back(last_ptr).unwrap();
    }

    // SAFETY: middle_ptr is live and belongs to this list.
    unsafe { list.remove(middle_ptr).unwrap() };
    assert_eq!(list.iter().copied().collect::<std::vec::Vec<_>>(), [10, 30]);
    assert!(!middle.as_ref().get_ref().is_linked());
}
