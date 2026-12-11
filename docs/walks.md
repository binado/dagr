# Walking the graph

Use `parents` and `children` to visit direct neighbors in ascending node order.
Use `ancestors` and `descendants` to collect transitive neighbors, including
the starting nodes. The lazy variants, `walk_ancestors` and
`walk_descendants`, traverse breadth first. Call `prune` to skip expanding
the node just yielded.

For scheduling, choose the method that fits how tasks finish:

- `topological` yields each node after its parents, breaking ties by the
  lowest node index.
- `layers` groups nodes into waves. Each wave can run after all earlier
  waves finish.
- `ready` takes a set of completed nodes and yields unfinished nodes whose
  parents have all completed. Call it again as tasks finish.

Use `path(from, to)` to find a shortest directed path, including both
endpoints. If an attempted edge from `parent` to `child` would close a cycle,
`path(child, parent)` shows the existing return path.
