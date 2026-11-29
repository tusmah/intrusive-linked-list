use core::pin::Pin;
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut nodes: Vec<Pin<Box<Node<u32>>>> =
        (0..5).map(|value| Box::pin(Node::new(value))).collect();
    let mut list = IntrusiveList::new();

    for node in &mut nodes {
        let pointer = node.as_mut().as_non_null();
        // SAFETY: the pinned boxes stay alive in `nodes` until after the list.
        unsafe { list.push_back(pointer).unwrap() };
    }

    assert_eq!(list.len(), 5);
    assert_eq!(list.iter().copied().sum::<u32>(), 10);
    list.clear();
}
