use core::hint::black_box;
use core::pin::Pin;
use core::ptr::NonNull;
use intrusive_linked_list::{IntrusiveList, Node};
use std::collections::LinkedList;
use std::time::{Duration, Instant};

const ITERATIONS: usize = 200_000;
const BATCH_NODES: usize = 4_096;
const SAMPLES: usize = 7;

fn time(operation: impl FnOnce()) -> Duration {
    let start = Instant::now();
    operation();
    start.elapsed()
}

fn report(name: &str, unit: &str, values: &mut [f64; SAMPLES]) {
    values.sort_by(f64::total_cmp);
    println!(
        "{name:34} median {:8.2} ns/{unit} (range {:8.2}–{:8.2})",
        values[SAMPLES / 2],
        values[0],
        values[SAMPLES - 1]
    );
}

fn make_nodes(count: usize) -> Vec<Pin<Box<Node<u64>>>> {
    (0..count as u64)
        .map(|value| Box::pin(Node::new(value)))
        .collect()
}

fn node_pointers(nodes: &mut [Pin<Box<Node<u64>>>]) -> Vec<NonNull<Node<u64>>> {
    nodes
        .iter_mut()
        .map(|node| node.as_mut().as_non_null())
        .collect()
}

fn bench_push<const FRONT: bool>() {
    let label = if FRONT { "push_front" } else { "push_back" };
    let mut intrusive_samples = [0.0; SAMPLES];
    let mut standard_samples = [0.0; SAMPLES];

    for sample in 0..SAMPLES {
        let mut nodes = make_nodes(BATCH_NODES);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        let intrusive_duration = time(|| {
            for pointer in pointers.iter().copied() {
                // SAFETY: pointers are detached pinned nodes kept alive through list cleanup.
                unsafe {
                    if FRONT {
                        intrusive.push_front(pointer).unwrap()
                    } else {
                        intrusive.push_back(pointer).unwrap()
                    }
                };
            }
        });
        intrusive_samples[sample] = intrusive_duration.as_nanos() as f64 / BATCH_NODES as f64;
        intrusive.clear();

        let mut standard = LinkedList::new();
        let standard_duration = time(|| {
            for value in 0..BATCH_NODES as u64 {
                if FRONT {
                    standard.push_front(black_box(value));
                } else {
                    standard.push_back(black_box(value));
                }
            }
        });
        standard_samples[sample] = standard_duration.as_nanos() as f64 / BATCH_NODES as f64;
        assert_eq!(standard.len(), BATCH_NODES);
    }

    println!("{label} ({BATCH_NODES} insertions/sample):");
    report(
        "intrusive (nodes preallocated)",
        "node",
        &mut intrusive_samples,
    );
    report(
        "std::collections::LinkedList",
        "node",
        &mut standard_samples,
    );
}

fn bench_pop<const FRONT: bool>() {
    let label = if FRONT { "pop_front" } else { "pop_back" };
    let mut intrusive_samples = [0.0; SAMPLES];
    let mut standard_samples = [0.0; SAMPLES];

    for sample in 0..SAMPLES {
        let mut nodes = make_nodes(BATCH_NODES);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        for pointer in pointers.iter().copied() {
            // SAFETY: pointers refer to detached, pinned nodes kept alive through list cleanup.
            unsafe { intrusive.push_back(pointer).unwrap() };
        }

        let intrusive_duration = time(|| {
            for _ in 0..BATCH_NODES {
                black_box(if FRONT {
                    intrusive.pop_front().unwrap()
                } else {
                    intrusive.pop_back().unwrap()
                });
            }
        });
        intrusive_samples[sample] = intrusive_duration.as_nanos() as f64 / BATCH_NODES as f64;

        let mut standard: LinkedList<u64> = (0..BATCH_NODES as u64).collect();
        let standard_duration = time(|| {
            for _ in 0..BATCH_NODES {
                black_box(if FRONT {
                    standard.pop_front().unwrap()
                } else {
                    standard.pop_back().unwrap()
                });
            }
        });
        standard_samples[sample] = standard_duration.as_nanos() as f64 / BATCH_NODES as f64;
        assert!(intrusive.is_empty());
        assert!(standard.is_empty());
    }

    println!("{label} ({BATCH_NODES} removals/sample):");
    report("intrusive", "node", &mut intrusive_samples);
    report(
        "std::collections::LinkedList",
        "node",
        &mut standard_samples,
    );
}

fn bench_accessor(
    name: &str,
    intrusive_access: impl Fn(&IntrusiveList<u64>) -> u64,
    standard_access: impl Fn(&LinkedList<u64>) -> u64,
) {
    let mut intrusive_samples = [0.0; SAMPLES];
    let mut standard_samples = [0.0; SAMPLES];

    for sample in 0..SAMPLES {
        let mut nodes = make_nodes(2);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        for pointer in pointers.iter().take(2).copied() {
            // SAFETY: pointers refer to detached, pinned nodes kept alive through list cleanup.
            unsafe { intrusive.push_back(pointer).unwrap() };
        }
        let standard: LinkedList<u64> = [0, 1].into_iter().collect();

        let intrusive_duration = time(|| {
            for _ in 0..ITERATIONS {
                black_box(intrusive_access(&intrusive));
            }
        });
        intrusive_samples[sample] = intrusive_duration.as_nanos() as f64 / ITERATIONS as f64;

        let standard_duration = time(|| {
            for _ in 0..ITERATIONS {
                black_box(standard_access(&standard));
            }
        });
        standard_samples[sample] = standard_duration.as_nanos() as f64 / ITERATIONS as f64;
        black_box(sample);
    }

    println!("{name} ({ITERATIONS} calls/sample):");
    report("intrusive", "call", &mut intrusive_samples);
    report(
        "std::collections::LinkedList",
        "call",
        &mut standard_samples,
    );
}

fn bench_traversal<const REVERSE: bool>() {
    let label = if REVERSE {
        "reverse traversal"
    } else {
        "forward traversal"
    };
    let mut intrusive_samples = [0.0; SAMPLES];
    let mut standard_samples = [0.0; SAMPLES];

    for sample in 0..SAMPLES {
        let mut nodes = make_nodes(BATCH_NODES);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        for pointer in pointers.iter().copied() {
            // SAFETY: pointers refer to detached, pinned nodes kept alive through list cleanup.
            unsafe { intrusive.push_back(pointer).unwrap() };
        }

        let intrusive_duration = time(|| {
            let sum = if REVERSE {
                intrusive.iter().rev().copied().sum::<u64>()
            } else {
                intrusive.iter().copied().sum::<u64>()
            };
            black_box(sum);
        });
        intrusive_samples[sample] = intrusive_duration.as_nanos() as f64 / BATCH_NODES as f64;

        let standard: LinkedList<u64> = (0..BATCH_NODES as u64).collect();
        let standard_duration = time(|| {
            let sum = if REVERSE {
                standard.iter().rev().copied().sum::<u64>()
            } else {
                standard.iter().copied().sum::<u64>()
            };
            black_box(sum);
        });
        standard_samples[sample] = standard_duration.as_nanos() as f64 / BATCH_NODES as f64;
        black_box(sample);
    }

    println!("{label} ({BATCH_NODES} nodes/sample):");
    report("intrusive", "node", &mut intrusive_samples);
    report(
        "std::collections::LinkedList",
        "node",
        &mut standard_samples,
    );
}

fn bench_insert<const BEFORE: bool>() {
    let label = if BEFORE {
        "insert_before (known anchor)"
    } else {
        "insert_after (known anchor)"
    };
    let mut samples = [0.0; SAMPLES];

    for (sample, result) in samples.iter_mut().enumerate() {
        let mut anchor = Box::pin(Node::new(u64::MAX));
        let anchor_pointer = anchor.as_mut().as_non_null();
        let mut nodes = make_nodes(BATCH_NODES);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        // SAFETY: anchor is pinned and remains alive until the list is cleared.
        unsafe { intrusive.push_back(anchor_pointer).unwrap() };

        let duration = time(|| {
            for pointer in pointers.iter().copied() {
                // SAFETY: each pointer is a distinct detached pinned node; anchor is in this list.
                unsafe {
                    if BEFORE {
                        intrusive.insert_before(anchor_pointer, pointer).unwrap()
                    } else {
                        intrusive.insert_after(anchor_pointer, pointer).unwrap()
                    }
                };
            }
        });
        *result = duration.as_nanos() as f64 / BATCH_NODES as f64;
        intrusive.clear();
        black_box(sample);
    }

    println!("{label} ({BATCH_NODES} insertions/sample; no std node-handle equivalent):");
    report("intrusive", "node", &mut samples);
}

fn bench_remove() {
    let mut samples = [0.0; SAMPLES];

    for (sample, result) in samples.iter_mut().enumerate() {
        let mut nodes = make_nodes(BATCH_NODES);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        for pointer in pointers.iter().copied() {
            // SAFETY: pointers refer to detached, pinned nodes kept alive until after removal.
            unsafe { intrusive.push_back(pointer).unwrap() };
        }

        let duration = time(|| {
            for pointer in pointers.iter().copied() {
                // SAFETY: every pointer is a live member and removed exactly once.
                unsafe { intrusive.remove(pointer).unwrap() };
            }
        });
        *result = duration.as_nanos() as f64 / BATCH_NODES as f64;
        assert!(intrusive.is_empty());
        black_box(sample);
    }

    println!("{BATCH_NODES} arbitrary removals/sample (no std node-handle equivalent):");
    report("intrusive", "node", &mut samples);
}

fn bench_clear() {
    let mut intrusive_samples = [0.0; SAMPLES];
    let mut standard_samples = [0.0; SAMPLES];

    for sample in 0..SAMPLES {
        let mut nodes = make_nodes(BATCH_NODES);
        let pointers = node_pointers(&mut nodes);
        let mut intrusive = IntrusiveList::new();
        for pointer in pointers.iter().copied() {
            // SAFETY: pointers refer to detached, pinned nodes kept alive through list cleanup.
            unsafe { intrusive.push_back(pointer).unwrap() };
        }
        let intrusive_duration = time(|| intrusive.clear());
        intrusive_samples[sample] = intrusive_duration.as_nanos() as f64 / BATCH_NODES as f64;

        let mut standard: LinkedList<u64> = (0..BATCH_NODES as u64).collect();
        let standard_duration = time(|| standard.clear());
        standard_samples[sample] = standard_duration.as_nanos() as f64 / BATCH_NODES as f64;
        assert!(intrusive.is_empty());
        assert!(standard.is_empty());
        black_box(sample);
    }

    println!("clear ({BATCH_NODES} nodes/sample):");
    report("intrusive (nodes retained)", "node", &mut intrusive_samples);
    report(
        "std::collections::LinkedList",
        "node",
        &mut standard_samples,
    );
}

fn bench_construction() {
    let mut intrusive_samples = [0.0; SAMPLES];
    let mut standard_samples = [0.0; SAMPLES];

    for sample in 0..SAMPLES {
        let intrusive_duration = time(|| {
            for _ in 0..ITERATIONS {
                core::mem::forget(black_box(IntrusiveList::<u64>::new()));
            }
        });
        intrusive_samples[sample] = intrusive_duration.as_nanos() as f64 / ITERATIONS as f64;

        let standard_duration = time(|| {
            for _ in 0..ITERATIONS {
                core::mem::forget(black_box(LinkedList::<u64>::new()));
            }
        });
        standard_samples[sample] = standard_duration.as_nanos() as f64 / ITERATIONS as f64;
        black_box(sample);
    }

    println!("new ({ITERATIONS} constructions/sample):");
    report("intrusive", "construction", &mut intrusive_samples);
    report(
        "std::collections::LinkedList",
        "construction",
        &mut standard_samples,
    );
}

fn main() {
    println!("Release-mode microbenchmarks; medians/ranges from {SAMPLES} samples.\n");
    println!(
        "Node layout: Node<u8> = {} bytes; Node<u64> = {} bytes.\n",
        core::mem::size_of::<Node<u8>>(),
        core::mem::size_of::<Node<u64>>()
    );
    println!(
        "Intrusive nodes are caller-owned, pinned, and preallocated. Std owns its nodes; \
         push/pop and clear therefore include allocator work.\n"
    );

    bench_construction();
    println!();
    bench_push::<true>();
    println!();
    bench_push::<false>();
    println!();
    bench_pop::<true>();
    println!();
    bench_pop::<false>();
    println!();
    bench_accessor(
        "front",
        |list| list.front().copied().unwrap_or_default(),
        |list| list.front().copied().unwrap_or_default(),
    );
    println!();
    bench_accessor(
        "back",
        |list| list.back().copied().unwrap_or_default(),
        |list| list.back().copied().unwrap_or_default(),
    );
    println!();
    bench_accessor("len", |list| list.len() as u64, |list| list.len() as u64);
    println!();
    bench_accessor(
        "is_empty",
        |list| u64::from(list.is_empty()),
        |list| u64::from(list.is_empty()),
    );
    println!();
    bench_traversal::<false>();
    println!();
    bench_traversal::<true>();
    println!();
    bench_insert::<true>();
    println!();
    bench_insert::<false>();
    println!();
    bench_remove();
    println!();
    bench_clear();
}
