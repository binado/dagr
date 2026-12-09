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

## Setup

Install [Rust](https://rustup.rs/) 1.88 or newer and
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

## Update from the template

The template runs `cargo generate-lockfile`, so updates must explicitly trust it:

```console
copier update --trust
```

Pinned to the Copier release this template targets:

```console
uvx copier@9.19.1 update --trust
```

Review the changes, run `mise run ci`, and commit the template updates together
with the refreshed `Cargo.lock`.

## License

MIT. See [LICENSE](LICENSE).
