# Getting started

dagr is a Rust library for deterministic directed acyclic graphs. It supports
dependency scheduling and lineage queries. Add it to a project using Rust 1.85
or newer:

```console
cargo add dagr
```

An edge points from a parent to a child. In this example, fetching must
finish before building:

```rust
use dagr::Dag;

let mut dag = Dag::new();
let fetch = dag.add_node();
let build = dag.add_node();

dag.add_edge(fetch, build).expect("no cycle");
assert!(dag.add_edge(build, fetch).is_err());
assert_eq!(dag.topological().collect::<Vec<_>>(), [fetch, build]);
```

Adding an edge that would close a cycle returns `WouldCycle` and leaves the
graph unchanged. Nodes are assigned dense indices in insertion order. Store
payloads separately, for example in a `Vec` indexed by `node.index()`.

See [Walking the graph](walks.md) for traversal and scheduling methods and
[docs.rs](https://docs.rs/dagr) for the Rust API reference.
