# AGENTS.md

Repo-wide guidance for AI agents. Crate-specific rules live in `crates/<crate>/AGENTS.md`.

- Commits must follow Conventional Commits.
- Keep `README.md` in sync with behavior. Keep the README and comments concise: detail belongs in rustdoc and tests.
- Don't use code comments to enforce invariance or patterns. Those should be manifested in the code design.
- Every walk is deterministic: neighbors come in ascending order and `topological` breaks ties by the lowest node. Don't add hash-ordered iteration.
- `Dag` stores no payloads, and nodes are dense indices. Out-of-range nodes panic; a cycle-closing edge returns `WouldCycle` and leaves the graph unchanged.
- `crates/dagr/README.md` is the crate's rustdoc (`include_str!`), so its examples run as doctests.

## Commands

MSRV is Rust 1.85.

```bash
mise run ci                                # format-check + lint + test + build + doc
cargo test -p dagr --test dag <name>       # one integration test by name filter
```

## Crates

- `crates/dagr/`: Library.
