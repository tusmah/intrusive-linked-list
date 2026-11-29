use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut first = Box::pin(Node::new("first"));
    let mut second = Box::pin(Node::new("second"));
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: the leaked nodes stay pinned and alive; each is linked once.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(second_ptr).unwrap();
    }

    assert_eq!(
        list.iter().copied().collect::<std::vec::Vec<_>>(),
        ["first", "second"]
    );
    assert_eq!(list.front(), Some(&"first"));
}
