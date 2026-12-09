#![doc = include_str!("../README.md")]

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, VecDeque};
use std::fmt;

use petgraph::Direction::{self, Incoming, Outgoing};
use petgraph::acyclic::Acyclic;
use petgraph::data::Build;
use petgraph::graph::{DiGraph, NodeIndex};

/// A node of a [`Dag`].
///
/// Nodes are dense indices: the `n`-th node added to a graph is `Node::new(n)`.
/// A `Dag` stores no payloads, so keep yours in a `Vec` indexed by
/// [`Node::index`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Node(usize);

impl Node {
    /// The node with the given dense index.
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// This node's dense index.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }

    fn petgraph(self) -> NodeIndex {
        NodeIndex::new(self.0)
    }
}

/// The edge from `parent` to `child` was rejected because it would close a
/// cycle. A self-loop has `parent == child`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WouldCycle {
    /// The rejected edge's parent.
    pub parent: Node,
    /// The rejected edge's child.
    pub child: Node,
}

impl fmt::Display for WouldCycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "an edge from node {} to node {} would create a cycle",
            self.parent.0, self.child.0
        )
    }
}

impl std::error::Error for WouldCycle {}

/// A directed acyclic graph of [`Node`]s.
///
/// An edge goes from a parent to a child, and parents come before children.
#[derive(Clone, Debug, Default)]
pub struct Dag {
    graph: Acyclic<DiGraph<(), ()>>,
}

impl Dag {
    /// An empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A graph of `count` nodes, `Node::new(0)` to `Node::new(count - 1)`, and no edges.
    #[must_use]
    pub fn with_nodes(count: usize) -> Self {
        let mut dag = Self::new();
        for _ in 0..count {
            dag.add_node();
        }
        dag
    }

    /// A graph of `count` nodes and the given `(parent, child)` edges.
    /// Duplicate edges collapse into one.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// assert!(Dag::from_edges(3, [(a, b), (b, c)]).is_ok());
    /// assert!(Dag::from_edges(3, [(a, b), (b, c), (c, a)]).is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the first edge that would close a cycle.
    ///
    /// # Panics
    ///
    /// Panics if an edge names a node with an index of `count` or more.
    pub fn from_edges(
        count: usize,
        edges: impl IntoIterator<Item = (Node, Node)>,
    ) -> Result<Self, WouldCycle> {
        let mut dag = Self::with_nodes(count);
        for (parent, child) in edges {
            dag.add_edge(parent, child)?;
        }
        Ok(dag)
    }

    /// Add a node with no edges and return it.
    pub fn add_node(&mut self) -> Node {
        Node(self.graph.add_node(()).index())
    }

    /// Add an edge from `parent` to `child`.
    ///
    /// Adding an edge that already exists succeeds and changes nothing.
    ///
    /// ```
    /// use dagr::{Dag, WouldCycle};
    ///
    /// let mut dag = Dag::new();
    /// let (a, b) = (dag.add_node(), dag.add_node());
    /// dag.add_edge(a, b)?;
    /// assert_eq!(dag.add_edge(b, a), Err(WouldCycle { parent: b, child: a }));
    /// # Ok::<(), WouldCycle>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`WouldCycle`] if the edge is a self-loop or would close a
    /// cycle. The graph is then unchanged.
    ///
    /// # Panics
    ///
    /// Panics if `parent` or `child` is not in the graph.
    pub fn add_edge(&mut self, parent: Node, child: Node) -> Result<(), WouldCycle> {
        self.check(parent);
        self.check(child);
        self.graph
            .try_update_edge(parent.petgraph(), child.petgraph(), ())
            .map(drop)
            .map_err(|_| WouldCycle { parent, child })
    }

    /// The number of nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.graph.node_count()
    }

    /// Whether the graph has no nodes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The number of edges.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// Whether `node` is in the graph, that is, whether its index is below
    /// [`Dag::len`].
    #[must_use]
    pub fn contains(&self, node: Node) -> bool {
        node.0 < self.len()
    }

    /// Every node, in ascending order.
    pub fn nodes(&self) -> impl Iterator<Item = Node> + use<> {
        (0..self.len()).map(Node)
    }

    /// Every `(parent, child)` edge, in ascending order.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(b, c), (a, c), (a, b)])?;
    /// assert_eq!(dag.edges().collect::<Vec<_>>(), [(a, b), (a, c), (b, c)]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    pub fn edges(&self) -> impl Iterator<Item = (Node, Node)> + '_ {
        self.nodes()
            .flat_map(move |parent| self.children(parent).map(move |child| (parent, child)))
    }

    /// Whether there is an edge from `parent` to `child`.
    ///
    /// # Panics
    ///
    /// Panics if `parent` or `child` is not in the graph.
    #[must_use]
    pub fn has_edge(&self, parent: Node, child: Node) -> bool {
        self.check(parent);
        self.check(child);
        self.graph
            .find_edge(parent.petgraph(), child.petgraph())
            .is_some()
    }

    /// The direct parents of `node`, in ascending order.
    ///
    /// # Panics
    ///
    /// Panics if `node` is not in the graph.
    pub fn parents(&self, node: Node) -> impl Iterator<Item = Node> + '_ {
        self.neighbors(node, Incoming)
    }

    /// The direct children of `node`, in ascending order.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, c), (a, b)])?;
    /// assert_eq!(dag.children(a).collect::<Vec<_>>(), [b, c]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `node` is not in the graph.
    pub fn children(&self, node: Node) -> impl Iterator<Item = Node> + '_ {
        self.neighbors(node, Outgoing)
    }

    /// The number of direct parents of `node`.
    ///
    /// # Panics
    ///
    /// Panics if `node` is not in the graph.
    #[must_use]
    pub fn parent_count(&self, node: Node) -> usize {
        self.neighbor_count(node, Incoming)
    }

    /// The number of direct children of `node`.
    ///
    /// # Panics
    ///
    /// Panics if `node` is not in the graph.
    #[must_use]
    pub fn child_count(&self, node: Node) -> usize {
        self.neighbor_count(node, Outgoing)
    }

    /// Nodes with no parents, in ascending order.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, b), (c, b)])?;
    /// assert_eq!(dag.roots().collect::<Vec<_>>(), [a, c]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    pub fn roots(&self) -> impl Iterator<Item = Node> + '_ {
        self.nodes().filter(|&node| {
            self.graph
                .neighbors_directed(node.petgraph(), Incoming)
                .next()
                .is_none()
        })
    }

    /// Nodes with no children, in ascending order.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, b), (a, c)])?;
    /// assert_eq!(dag.leaves().collect::<Vec<_>>(), [b, c]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    pub fn leaves(&self) -> impl Iterator<Item = Node> + '_ {
        self.nodes().filter(|&node| {
            self.graph
                .neighbors_directed(node.petgraph(), Outgoing)
                .next()
                .is_none()
        })
    }

    /// The given nodes and all their transitive parents.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c, d] = [0, 1, 2, 3].map(Node::new);
    /// let dag = Dag::from_edges(4, [(a, b), (b, c), (d, c)])?;
    /// assert_eq!(dag.ancestors([b]), [a, b].into());
    /// assert_eq!(dag.ancestors([c]), [a, b, c, d].into());
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a given node is not in the graph.
    pub fn ancestors(&self, nodes: impl IntoIterator<Item = Node>) -> BTreeSet<Node> {
        self.walk_ancestors(nodes).collect()
    }

    /// The given nodes and all their transitive children.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c, d] = [0, 1, 2, 3].map(Node::new);
    /// let dag = Dag::from_edges(4, [(a, b), (b, c), (d, c)])?;
    /// assert_eq!(dag.descendants([a]), [a, b, c].into());
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a given node is not in the graph.
    pub fn descendants(&self, nodes: impl IntoIterator<Item = Node>) -> BTreeSet<Node> {
        self.walk_descendants(nodes).collect()
    }

    /// A shortest path from `from` to `to` (inclusive), breaking ties
    /// lexicographically by ascending [`Node`], or `None` if `to` is not
    /// reachable from `from`.
    ///
    /// When [`Dag::add_edge`] returns [`WouldCycle`], `dag.path(child, parent)`
    /// returns the existing path that would be closed into a cycle.
    ///
    /// ```
    /// use dagr::{Dag, Node, WouldCycle};
    ///
    /// let [a, b, c, d] = [0, 1, 2, 3].map(Node::new);
    /// let mut dag = Dag::from_edges(4, [(a, b), (a, c), (b, d), (c, d)])?;
    /// assert_eq!(dag.path(a, d), Some(vec![a, b, d]));
    /// let Err(WouldCycle { parent, child }) = dag.add_edge(d, a) else {
    ///     unreachable!();
    /// };
    /// assert_eq!(dag.path(child, parent), Some(vec![a, b, d]));
    /// # Ok::<(), WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `from` or `to` is not in the graph.
    #[must_use]
    pub fn path(&self, from: Node, to: Node) -> Option<Vec<Node>> {
        self.check(from);
        self.check(to);
        if from == to {
            return Some(vec![from]);
        }
        let mut prev = vec![None; self.len()];
        let mut seen = vec![false; self.len()];
        seen[from.0] = true;
        let mut queue = VecDeque::from([from]);
        while let Some(node) = queue.pop_front() {
            for child in self.children(node) {
                if std::mem::replace(&mut seen[child.0], true) {
                    continue;
                }
                prev[child.0] = Some(node);
                if child == to {
                    let mut path = vec![to];
                    let mut cur = to;
                    while let Some(parent) = prev[cur.0] {
                        path.push(parent);
                        cur = parent;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(child);
            }
        }
        None
    }

    /// The nodes not in `done` whose parents are all in `done`, in ascending order.
    ///
    /// ```
    /// use std::collections::BTreeSet;
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, b), (a, c), (b, c)])?;
    /// let mut done = BTreeSet::new();
    /// assert_eq!(dag.ready(&done).collect::<Vec<_>>(), [a]);
    /// done.insert(a);
    /// assert_eq!(dag.ready(&done).collect::<Vec<_>>(), [b]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    pub fn ready<'a>(&'a self, done: &'a BTreeSet<Node>) -> impl Iterator<Item = Node> + 'a {
        self.nodes()
            .filter(|node| !done.contains(node) && self.parents(*node).all(|p| done.contains(&p)))
    }

    /// Every node, parents before children. Among nodes whose parents have
    /// all been yielded, the lowest comes first, so the order depends only
    /// on the nodes and edges.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(c, a)])?;
    /// assert_eq!(dag.topological().collect::<Vec<_>>(), [b, c, a]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    pub fn topological(&self) -> impl Iterator<Item = Node> + '_ {
        let mut waiting: Vec<usize> = self.nodes().map(|n| self.parent_count(n)).collect();
        let mut ready: BinaryHeap<Reverse<Node>> = self
            .nodes()
            .filter(|n| waiting[n.0] == 0)
            .map(Reverse)
            .collect();
        std::iter::from_fn(move || {
            let Reverse(node) = ready.pop()?;
            for child in self.children(node) {
                waiting[child.0] -= 1;
                if waiting[child.0] == 0 {
                    ready.push(Reverse(child));
                }
            }
            Some(node)
        })
    }

    /// Partition every node into topological waves, each in ascending order.
    ///
    /// Layer `0` contains all nodes with no parents; each subsequent layer
    /// contains the nodes whose parents all appear in earlier layers.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c, d] = [0, 1, 2, 3].map(Node::new);
    /// let dag = Dag::from_edges(4, [(a, b), (a, c), (b, d), (c, d)])?;
    /// assert_eq!(dag.layers(), vec![vec![a], vec![b, c], vec![d]]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    #[must_use]
    pub fn layers(&self) -> Vec<Vec<Node>> {
        if self.is_empty() {
            return Vec::new();
        }
        let mut waiting: Vec<usize> = self
            .nodes()
            .map(|n| {
                self.graph
                    .neighbors_directed(n.petgraph(), Incoming)
                    .count()
            })
            .collect();
        let mut depth = vec![0usize; self.len()];
        let mut queue: VecDeque<Node> = self.nodes().filter(|n| waiting[n.0] == 0).collect();
        let mut max_depth = 0;
        while let Some(node) = queue.pop_front() {
            let next_depth = depth[node.0] + 1;
            for child in self.graph.neighbors_directed(node.petgraph(), Outgoing) {
                let index = child.index();
                if next_depth > depth[index] {
                    depth[index] = next_depth;
                    max_depth = max_depth.max(next_depth);
                }
                waiting[index] -= 1;
                if waiting[index] == 0 {
                    queue.push_back(Node(index));
                }
            }
        }
        let mut layers = vec![Vec::new(); max_depth + 1];
        for node in self.nodes() {
            layers[depth[node.0]].push(node);
        }
        layers
    }

    /// The graph induced by `keep`, renumbered so that the `i`-th kept node
    /// in ascending order becomes `Node::new(i)`, and the old node for each
    /// new index. Duplicates in `keep` count once.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, b), (a, c)])?;
    /// let (sub, old) = dag.subgraph([a, c]);
    /// assert_eq!(old, [a, c]);
    /// assert_eq!(sub.children(Node::new(0)).collect::<Vec<_>>(), [Node::new(1)]);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if `keep` holds a node that is not in the graph.
    #[must_use]
    pub fn subgraph(&self, keep: impl IntoIterator<Item = Node>) -> (Dag, Vec<Node>) {
        let keep: BTreeSet<Node> = keep.into_iter().inspect(|&n| self.check(n)).collect();
        let old: Vec<Node> = keep.into_iter().collect();
        let mut new = vec![None; self.len()];
        for (index, node) in old.iter().enumerate() {
            new[node.0] = Some(Node(index));
        }
        let edges = self
            .edges()
            .filter_map(|(parent, child)| Some((new[parent.0]?, new[child.0]?)));
        let sub = Dag::from_edges(old.len(), edges).expect("a subgraph of a DAG is acyclic");
        (sub, old)
    }

    /// A lazy walk over the given nodes and their transitive parents. It
    /// yields each node at most once: the given nodes first, then the rest
    /// breadth first, with each node's parents in ascending order. Call
    /// [`Walk::prune`] to skip the parents of the node just yielded.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, b), (b, c)])?;
    /// let mut walk = dag.walk_ancestors([c]);
    /// assert_eq!(walk.next(), Some(c));
    /// assert_eq!(walk.next(), Some(b));
    /// walk.prune();
    /// assert_eq!(walk.next(), None);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a given node is not in the graph.
    pub fn walk_ancestors(&self, nodes: impl IntoIterator<Item = Node>) -> Walk<'_> {
        Walk::new(self, Incoming, nodes)
    }

    /// A lazy walk over the given nodes and their transitive children. It
    /// yields each node at most once: the given nodes first, then the rest
    /// breadth first, with each node's children in ascending order. Call
    /// [`Walk::prune`] to skip the children of the node just yielded.
    ///
    /// ```
    /// use dagr::{Dag, Node};
    ///
    /// let [a, b, c] = [0, 1, 2].map(Node::new);
    /// let dag = Dag::from_edges(3, [(a, b), (b, c)])?;
    /// let mut walk = dag.walk_descendants([a]);
    /// assert_eq!(walk.next(), Some(a));
    /// assert_eq!(walk.next(), Some(b));
    /// walk.prune();
    /// assert_eq!(walk.next(), None);
    /// # Ok::<(), dagr::WouldCycle>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if a given node is not in the graph.
    pub fn walk_descendants(&self, nodes: impl IntoIterator<Item = Node>) -> Walk<'_> {
        Walk::new(self, Outgoing, nodes)
    }

    fn neighbors(&self, node: Node, direction: Direction) -> impl Iterator<Item = Node> + use<> {
        self.check(node);
        let mut nodes: Vec<Node> = self
            .graph
            .neighbors_directed(node.petgraph(), direction)
            .map(|n| Node(n.index()))
            .collect();
        nodes.sort_unstable();
        nodes.into_iter()
    }

    #[track_caller]
    fn neighbor_count(&self, node: Node, direction: Direction) -> usize {
        self.check(node);
        self.graph
            .neighbors_directed(node.petgraph(), direction)
            .count()
    }

    #[track_caller]
    fn check(&self, node: Node) {
        assert!(
            self.contains(node),
            "node {} is not in this graph of {} nodes",
            node.0,
            self.len()
        );
    }
}

/// A lazy walk over ancestors or descendants, returned by
/// [`Dag::walk_ancestors`] and [`Dag::walk_descendants`].
#[derive(Clone, Debug)]
pub struct Walk<'a> {
    dag: &'a Dag,
    direction: Direction,
    queue: VecDeque<Node>,
    seen: Vec<bool>,
    expand: Option<Node>,
}

impl<'a> Walk<'a> {
    #[track_caller]
    fn new(dag: &'a Dag, direction: Direction, nodes: impl IntoIterator<Item = Node>) -> Self {
        let mut walk = Walk {
            dag,
            direction,
            queue: VecDeque::new(),
            seen: vec![false; dag.len()],
            expand: None,
        };
        for node in nodes {
            dag.check(node);
            walk.discover(node);
        }
        walk
    }

    /// Do not walk past the node that `next` returned last: skip its parents
    /// in an ancestor walk, or its children in a descendant walk. Before the
    /// first `next`, or a second time, this does nothing.
    pub fn prune(&mut self) {
        self.expand = None;
    }

    fn discover(&mut self, node: Node) {
        if !std::mem::replace(&mut self.seen[node.0], true) {
            self.queue.push_back(node);
        }
    }
}

impl Iterator for Walk<'_> {
    type Item = Node;

    fn next(&mut self) -> Option<Node> {
        if let Some(node) = self.expand.take() {
            for next in self.dag.neighbors(node, self.direction) {
                self.discover(next);
            }
        }
        let node = self.queue.pop_front()?;
        self.expand = Some(node);
        Some(node)
    }
}
