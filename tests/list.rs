use core::pin::Pin;
use intrusive_linked_list::{IntrusiveList, ListError, Node};

fn node<T>(value: T) -> Pin<Box<Node<T>>> {
    Box::pin(Node::new(value))
}

#[test]
fn pushes_iterates_and_pops_both_ends() {
    let mut first = node(1);
    let mut second = node(2);
    let mut third = node(3);
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let third_ptr = third.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: pinned nodes outlive the list and are not linked elsewhere.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(second_ptr).unwrap();
        list.push_front(third_ptr).unwrap();
    }

    assert_eq!(list.iter().copied().collect::<Vec<_>>(), [3, 1, 2]);
    assert_eq!(list.front(), Some(&3));
    assert_eq!(list.back(), Some(&2));
    assert_eq!(list.len(), 3);

    assert_eq!(list.pop_front(), Some(third_ptr));
    assert_eq!(list.pop_back(), Some(second_ptr));
    assert_eq!(list.pop_back(), Some(first_ptr));
    assert!(list.is_empty());
    assert!(!first.as_ref().get_ref().is_linked());
}

#[test]
fn inserts_before_and_after_and_removes_arbitrarily() {
    let mut first = node(1);
    let mut second = node(2);
    let mut third = node(3);
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let third_ptr = third.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: pointers refer to pinned nodes that outlive this list; anchors
    // belong to this list and inserted nodes are detached.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(third_ptr).unwrap();
        list.insert_after(first_ptr, second_ptr).unwrap();
    }
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);

    // SAFETY: second_ptr points to a live node in this list.
    unsafe { list.remove(second_ptr).unwrap() };
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), [1, 3]);
    assert!(!second.as_ref().get_ref().is_linked());
}

#[test]
fn rejects_inserting_a_node_twice() {
    let mut value = node(7);
    let pointer = value.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: the pinned node outlives the list.
    unsafe {
        list.push_back(pointer).unwrap();
        assert_eq!(list.push_back(pointer), Err(ListError::AlreadyLinked));
    }
}

#[test]
fn clear_detaches_every_node() {
    let mut first = node(1);
    let mut second = node(2);
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: pinned nodes outlive the list.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(second_ptr).unwrap();
    }
    list.clear();

    assert!(list.is_empty());
    assert!(!first.as_ref().get_ref().is_linked());
    assert!(!second.as_ref().get_ref().is_linked());
}

#[test]
fn iterator_supports_interleaved_double_ended_iteration() {
    let mut nodes = [node(1), node(2), node(3), node(4)];
    let mut list = IntrusiveList::new();

    for pinned in &mut nodes {
        let pointer = pinned.as_mut().as_non_null();
        // SAFETY: all nodes are pinned, live, and linked into only this list.
        unsafe { list.push_back(pointer).unwrap() };
    }

    let mut iter = list.iter();
    assert_eq!(iter.next(), Some(&1));
    assert_eq!(iter.next_back(), Some(&4));
    assert_eq!(iter.next_back(), Some(&3));
    assert_eq!(iter.next(), Some(&2));
    assert_eq!(iter.next(), None);
}

#[test]
fn shared_value_reference_remains_valid_when_unlinking() {
    let mut value = node(42);
    let pointer = value.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: the pinned node outlives the list.
    unsafe { list.push_back(pointer).unwrap() };
    let shared_value = value.as_ref().get_ref().value();

    // SAFETY: pointer refers to a live member of this list.
    unsafe { list.remove(pointer).unwrap() };
    assert_eq!(*shared_value, 42);
}

#[test]
fn insert_before_updates_the_head_and_preserves_iteration_order() {
    let mut first = node(1);
    let mut second = node(2);
    let mut third = node(3);
    let first_ptr = first.as_mut().as_non_null();
    let second_ptr = second.as_mut().as_non_null();
    let third_ptr = third.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: pinned nodes outlive the list, and first_ptr is the current head.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(third_ptr).unwrap();
        list.insert_before(first_ptr, second_ptr).unwrap();
    }

    assert_eq!(list.front(), Some(&2));
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), [2, 1, 3]);
}

#[test]
fn node_layout_has_no_unnecessary_padding() {
    use core::mem::{align_of, size_of};

    type Link = Option<core::ptr::NonNull<Node<u8>>>;
    let pointer_size = size_of::<Link>();
    let alignment = align_of::<Link>().max(align_of::<u8>());
    let unpadded_size = pointer_size * 2 + size_of::<u8>() + size_of::<bool>();
    let expected_size = unpadded_size.div_ceil(alignment) * alignment;

    assert_eq!(size_of::<Node<u8>>(), expected_size);
}
