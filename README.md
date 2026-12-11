# dagr

A small, deterministic directed acyclic graph with the walks schedulers and
caches need, such as a task runner's scheduler or a file-lineage cache.

An edge goes from a **parent** to a **child**, and parents come before
children. **Ancestors** follow parents transitively, **descendants** follow
children. Nodes are dense indices; keep payloads in your own `Vec` indexed by
`node.index()`.

```rust
use dagr::Dag;

let mut dag = Dag::new();
let (fetch, build) = (dag.add_node(), dag.add_node());
dag.add_edge(fetch, build).expect("no cycle");
assert!(dag.add_edge(build, fetch).is_err());
assert_eq!(dag.topological().collect::<Vec<_>>(), [fetch, build]);
```

Not provided: node or edge weights, removing nodes or edges, serde support, and
a CLI. See the [crate README](crates/dagr/README.md) for more.

[Read the guide](https://binado.github.io/dagr/) · [Rust API reference](https://docs.rs/dagr)

## Setup

Install [Rust](https://rustup.rs/) 1.85 or newer and
[mise](https://mise.jdx.dev/), then install prek and register the hooks:

```console
mise install
```

The hooks run `cargo fmt` and `cargo clippy`. Without mise, install
[prek](https://prek.j178.dev/) and run `prek install`.

## Development

```console
mise run ci
```

That checks formatting, denies clippy warnings, runs the tests, builds, and
builds the docs. The same checks without mise:

```console
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --all-features
```

## Build the guide

Install [mdBook](https://rust-lang.github.io/mdBook/) with
`cargo install mdbook --version 0.5.4 --locked`. Run `mise run book` to build
the guide into `target/book` or `mise run serve` for a local preview.

## See also

- [petgraph](https://github.com/petgraph/petgraph) — general-purpose graph
  library for Rust.
- [daggy](https://github.com/mitchmindtree/daggy) — directed acyclic graph
  built on petgraph.

## License

MIT. See [LICENSE](LICENSE).
