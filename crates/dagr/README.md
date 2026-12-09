# dagr

A small, deterministic directed acyclic graph with the walks schedulers and
caches need, such as a task runner's scheduler or a file-lineage cache.

An edge goes from a **parent** to a **child**, and parents come before
children. **Ancestors** follow parents transitively, **descendants** follow
children. Adding an edge that would close a cycle fails with `WouldCycle` and
leaves the graph unchanged.

Nodes are dense indices (`Node::new(0)`, `Node::new(1)`, ...) in the order they
were added. The graph stores no payloads: keep yours in a `Vec` indexed by
`node.index()`. Every walk is deterministic: neighbors come in ascending order,
and the topological order breaks ties by the lowest node.

```rust
use std::collections::BTreeSet;
use dagr::Dag;

let mut dag = Dag::new();
let fetch = dag.add_node();
let build = dag.add_node();
let test = dag.add_node();
dag.add_edge(fetch, build).expect("no cycle");
dag.add_edge(build, test).expect("no cycle");
assert!(dag.add_edge(test, fetch).is_err());

assert_eq!(dag.topological().collect::<Vec<_>>(), [fetch, build, test]);
assert_eq!(dag.ancestors([test]), [fetch, build, test].into());

let done = BTreeSet::from([fetch]);
assert_eq!(dag.ready(&done).collect::<Vec<_>>(), [build]);
```

Not provided: node or edge weights, removing nodes or edges, serde support, and
a CLI.

MSRV is Rust 1.85. Licensed under MIT. See the
[repository](https://github.com/binado/dagr) for the workspace.
