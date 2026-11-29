use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut first = Box::pin(Node::new("first"));
    let mut second = Box::pin(Node::new("second"));
    let mut inserted_before = Box::pin(Node::new("before second"));
    let mut inserted_after = Box::pin(Node::new("after second"));
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let before_ptr = inserted_before.as_mut().as_non_null();
    let after_ptr = inserted_after.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: every node is pinned, lives through list use, and is only linked once.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(second_ptr).unwrap();
        list.insert_before(second_ptr, before_ptr).unwrap();
        list.insert_after(second_ptr, after_ptr).unwrap();
    }

    assert_eq!(
        list.iter().copied().collect::<std::vec::Vec<_>>(),
        ["first", "before second", "second", "after second"]
    );
}
