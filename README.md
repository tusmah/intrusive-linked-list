# intrusive-linked-list

An allocation-free intrusive doubly linked list for `no_std` Rust. The list
stores non-owning pointers to caller-owned, pinned [`Node`] values. It supports
constant-time insertion at either end, insertion next to a known node, removal
by node pointer, and removal from either end.

The crate does not allocate, free, or move nodes. The caller chooses their
storage and is responsible for keeping each node pinned and alive while it is
linked. Since raw pointers cannot carry Rust lifetimes into the list, pointer
insertion and arbitrary removal are `unsafe`; follow each method's safety
contract.

## Add the crate

```toml
[dependencies]
intrusive-linked-list = "0.1"
```

## Quick start

```rust
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut red = Box::pin(Node::new("red"));
    let mut blue = Box::pin(Node::new("blue"));
    let red_ptr = red.as_mut().as_non_null();
    let blue_ptr = blue.as_mut().as_non_null();

    let mut list = IntrusiveList::new();
    // SAFETY: pinned nodes outlive the list and are not linked elsewhere.
    unsafe {
        list.push_back(red_ptr).unwrap();
        list.push_back(blue_ptr).unwrap();
    }

    assert_eq!(list.front(), Some(&"red"));
    assert_eq!(list.back(), Some(&"blue"));
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), ["red", "blue"]);
}
```

`Box::pin` is just one way to provide stable storage. In an embedded or
`no_std` application, nodes can instead live in static storage, a fixed arena,
or caller-owned pinned storage. Allocation is not performed by this crate.

### Stack-pinned nodes without allocation

The `pin!` macro provides stable stack storage without a heap allocator:

```rust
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
```

## Operations

### Insert at either end

`push_front` and `push_back` link a detached node in O(1):

```rust
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut one = Box::pin(Node::new(1));
    let mut two = Box::pin(Node::new(2));
    let one_ptr = one.as_mut().as_non_null();
    let two_ptr = two.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: nodes are pinned, live longer than the list, and are detached.
    unsafe {
        list.push_front(two_ptr).unwrap();
        list.push_back(one_ptr).unwrap();
    }
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), [2, 1]);
}
```

### Insert next to a known node

`insert_before` and `insert_after` are O(1) when the anchor pointer is known:

```rust
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut left = Box::pin(Node::new("left"));
    let mut anchor = Box::pin(Node::new("anchor"));
    let mut right = Box::pin(Node::new("right"));
    let left_ptr = left.as_mut().as_non_null();
    let anchor_ptr = anchor.as_mut().as_non_null();
    let right_ptr = right.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: all nodes are pinned and live; the anchor belongs to this list.
    unsafe {
        list.push_back(left_ptr).unwrap();
        list.push_back(right_ptr).unwrap();
        list.insert_before(right_ptr, anchor_ptr).unwrap();
        list.insert_after(anchor_ptr, right_ptr).unwrap();
    }
    assert_eq!(
        list.iter().copied().collect::<Vec<_>>(),
        ["left", "anchor", "right"]
    );
}
```

### Remove a particular node

Keep the `NonNull<Node<T>>` handle if the application needs to remove that
node later. Removal does not search the list:

```rust
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut first = Box::pin(Node::new(10));
    let mut target = Box::pin(Node::new(20));
    let mut last = Box::pin(Node::new(30));
    let first_ptr = first.as_mut().as_non_null();
    let target_ptr = target.as_mut().as_non_null();
    let last_ptr = last.as_mut().as_non_null();
    let mut list = IntrusiveList::new();

    // SAFETY: each pinned node outlives the list and is inserted once.
    unsafe {
        list.push_back(first_ptr).unwrap();
        list.push_back(target_ptr).unwrap();
        list.push_back(last_ptr).unwrap();
    }
    // SAFETY: target_ptr is live and is linked into this list.
    unsafe { list.remove(target_ptr).unwrap() };

    assert!(!target.as_ref().get_ref().is_linked());
    assert_eq!(list.iter().copied().collect::<Vec<_>>(), [10, 30]);
}
```

`pop_front` and `pop_back` are safe O(1) operations that return the detached
node pointer. Callers may then reuse that node or access its value. Do not
destroy or move a node while it remains linked.

### Heap-backed pool of nodes

Applications can keep the nodes in their own collection and link them in any
order. The list borrows neither the vector nor its elements at the type level,
so the unsafe lifetime contract still applies:

```rust
use core::pin::Pin;
use intrusive_linked_list::{IntrusiveList, Node};

fn main() {
    let mut nodes: Vec<Pin<Box<Node<u32>>>> =
        (0..8).map(|n| Box::pin(Node::new(n))).collect();
    let mut list = IntrusiveList::new();

    for node in &mut nodes {
        let pointer = node.as_mut().as_non_null();
        // SAFETY: every pinned box stays alive until after the list is dropped.
        unsafe { list.push_back(pointer).unwrap() };
    }
    assert_eq!(list.len(), 8);
    list.clear();
}
```

## Complexity

| Operation | Complexity |
| --- | ---: |
| `push_front`, `push_back` | O(1) |
| `insert_before`, `insert_after` with a known anchor | O(1) |
| `remove` with a known node pointer | O(1) |
| `pop_front`, `pop_back` | O(1) |
| `front`, `back`, `len`, `is_empty` | O(1) |
| `iter` traversal | O(n) |
| `clear` | O(n) |

## Safety contract

- Pin each node before linking it. Keep it alive and at the same address until
  it has been removed or the list is cleared/dropped.
- A node may be linked into only one list at a time. The insertion methods
  return `ListError::AlreadyLinked` if the node's linked state is already set.
- The pointer passed to `remove` must identify a node in that specific list;
  the pointer passed as an insertion anchor must also belong to that list.
- Do not create mutable references to a linked node or mutate its link state
  outside the list. Shared access to its value is available through `Node::value`
  and list accessors/iteration.
- Do not access or mutate list links concurrently through raw pointers. The
  list is not synchronized for cross-thread mutation.
- Keep node pointers valid for every list operation, including list destruction.

These are caller obligations because the collection deliberately uses
non-owning raw pointers and does not allocate or retain borrow lifetimes.

## Benchmark against the standard library

Run the release-mode microbenchmark:

```sh
cargo bench --bench operations
```

The benchmark measures each list operation in batches: 4,096 elements for
mutations, clearing, and traversal; 200,000 calls for construction and accessors.
Each row reports the median and full range from seven release-mode samples on
Rust 1.100.1, x86-64 Linux.

| Operation | Intrusive | `std::collections::LinkedList` |
| --- | ---: | ---: |
| `new()` | 1.12 ns/construction (1.12–1.44) | 1.12 ns/construction (1.03–1.23) |
| `push_front` | 3.57 ns/node (3.26–3.62) | 32.88 ns/node (30.10–61.32) |
| `push_back` | 3.13 ns/node (3.01–3.38) | 27.26 ns/node (26.98–34.10) |
| `pop_front` | 5.74 ns/node (4.13–5.83) | 36.43 ns/node (28.33–39.16) |
| `pop_back` | 6.35 ns/node (5.28–6.83) | 32.44 ns/node (29.60–35.70) |
| `front` | 0.72 ns/call (0.72–0.85) | 0.72 ns/call (0.72–0.88) |
| `back` | 0.65 ns/call (0.63–0.74) | 0.63 ns/call (0.63–0.79) |
| `len` | 0.63 ns/call (0.59–0.63) | 0.63 ns/call (0.59–0.71) |
| `is_empty` | 0.60 ns/call (0.59–0.60) | 0.60 ns/call (0.59–0.60) |
| Forward traversal | 2.43 ns/node (2.41–2.53) | 4.39 ns/node (2.39–5.26) |
| Reverse traversal | 2.42 ns/node (2.40–2.60) | 2.41 ns/node (2.39–2.43) |
| `insert_before` (known node pointer) | 2.42 ns/node (2.39–2.88) | No stable node-handle equivalent |
| `insert_after` (known node pointer) | 2.56 ns/node (2.53–2.65) | No stable node-handle equivalent |
| `remove` (known node pointer) | 2.39 ns/node (2.37–2.42) | No stable node-handle equivalent |
| `clear` | 2.92 ns/node (2.86–3.08) | 19.90 ns/node (19.88–21.97) |

`Default::default()` delegates to `IntrusiveList::new()`. The constructor row
measures `new()` only; empty collection destruction is excluded. Accessor
benchmarks use non-empty lists, and both traversal benchmarks sum the same
4,096 `u64` values.

Interpret the timings with care. Intrusive nodes are caller-owned, pinned, and
preallocated; std owns its nodes. Thus std push timings include node allocation,
and std pop timings include node deallocation, while intrusive push/pop only
relink existing nodes. Similarly, intrusive `clear()` detaches nodes but keeps
them allocated, whereas std `clear()` deallocates its list nodes. These rows
compare the operations as used, but are not allocation-equivalent. `Node<u8>`
occupies 24 bytes and `Node<u64>` 32 bytes on this target.

The standard library's stable `LinkedList` API does not expose a node handle,
so it cannot provide equivalent O(1) arbitrary removal or insertion around a
known node pointer. The intrusive timings for those operations have no std
counterpart. All figures are noisy microbenchmark snapshots, not universal
performance claims; they depend on CPU scheduling, cache state, allocator,
compiler, and workload.

Optimized assembly can be emitted from the current benchmark target with
`cargo rustc --release --bench operations -- --emit=asm`. The hot list methods
are inlined into direct pointer loads/stores and conditional branches; panic
calls are confined to invariant/error paths. `cargo asm`'s `target/<profile>/deps`
lookup is incompatible with this environment's Cargo artifact layout, so the
generated `.s` file must be inspected directly.

## License

Licensed under either of these at your option:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT))
