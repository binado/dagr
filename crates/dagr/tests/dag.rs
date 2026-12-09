use std::collections::BTreeSet;

use dagr::{Dag, Node, WouldCycle};

fn n(index: usize) -> Node {
    Node::new(index)
}

fn edges(dag: &Dag) -> Vec<(Node, Node)> {
    dag.edges().collect()
}

/// a -> b, a -> c, b -> d, c -> d
fn diamond() -> Dag {
    Dag::from_edges(4, [(n(0), n(1)), (n(0), n(2)), (n(1), n(3)), (n(2), n(3))]).unwrap()
}

/// A root, `layers` layers of two nodes each linked to both nodes of the next
/// layer, and a sink: `2^(layers + 1)` paths from root to sink.
fn layered_diamond(layers: usize) -> (Dag, Node, Node) {
    let mut dag = Dag::new();
    let root = dag.add_node();
    let mut previous = vec![root];
    for _ in 0..layers {
        let layer = [dag.add_node(), dag.add_node()];
        for &parent in &previous {
            for child in layer {
                dag.add_edge(parent, child).unwrap();
            }
        }
        previous = layer.to_vec();
    }
    let sink = dag.add_node();
    for parent in previous {
        dag.add_edge(parent, sink).unwrap();
    }
    (dag, root, sink)
}

/// A fixed-seed xorshift generator.
struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % bound as u64).unwrap()
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// A random DAG's node count and edges, in random order and with node labels
/// that do not follow the topological order.
fn random_dag(rng: &mut Rng) -> (usize, Vec<(Node, Node)>) {
    let count = 1 + rng.below(30);
    let mut label: Vec<usize> = (0..count).collect();
    rng.shuffle(&mut label);
    let mut edges = Vec::new();
    for i in 0..count {
        for j in i + 1..count {
            if rng.below(4) == 0 {
                edges.push((n(label[i]), n(label[j])));
            }
        }
    }
    rng.shuffle(&mut edges);
    (count, edges)
}

#[test]
fn self_loop_is_a_cycle() {
    let mut dag = Dag::with_nodes(1);
    assert_eq!(
        dag.add_edge(n(0), n(0)),
        Err(WouldCycle {
            parent: n(0),
            child: n(0)
        })
    );
    assert_eq!(edges(&dag), Vec::new());
}

#[test]
fn two_cycle_is_rejected_and_leaves_the_graph_unchanged() {
    let mut dag = Dag::from_edges(2, [(n(0), n(1))]).unwrap();
    assert_eq!(
        dag.add_edge(n(1), n(0)),
        Err(WouldCycle {
            parent: n(1),
            child: n(0)
        })
    );
    assert_eq!(edges(&dag), [(n(0), n(1))]);
}

#[test]
fn longer_cycle_is_rejected_and_leaves_the_graph_unchanged() {
    let mut dag = Dag::from_edges(5, (0..4).map(|i| (n(i), n(i + 1)))).unwrap();
    let before = edges(&dag);
    assert_eq!(
        dag.add_edge(n(4), n(1)),
        Err(WouldCycle {
            parent: n(4),
            child: n(1)
        })
    );
    assert_eq!(edges(&dag), before);
    assert_eq!(
        dag.topological().collect::<Vec<_>>(),
        (0..5).map(n).collect::<Vec<_>>()
    );
    dag.add_edge(n(1), n(4)).unwrap();
}

#[test]
fn from_edges_reports_the_first_rejected_edge() {
    let result = Dag::from_edges(3, [(n(0), n(1)), (n(1), n(2)), (n(2), n(0)), (n(0), n(2))]);
    assert_eq!(
        result.unwrap_err(),
        WouldCycle {
            parent: n(2),
            child: n(0)
        }
    );
}

#[test]
fn would_cycle_displays_without_a_trailing_newline() {
    let error: Box<dyn std::error::Error> = Box::new(WouldCycle {
        parent: n(2),
        child: n(0),
    });
    assert_eq!(
        error.to_string(),
        "an edge from node 2 to node 0 would create a cycle"
    );
}

#[test]
fn duplicate_edges_collapse() {
    let mut dag = Dag::from_edges(2, [(n(0), n(1)), (n(0), n(1))]).unwrap();
    dag.add_edge(n(0), n(1)).unwrap();
    assert_eq!(edges(&dag), [(n(0), n(1))]);
    assert_eq!(dag.parents(n(1)).count(), 1);
}

#[test]
fn neighbors_are_ascending_regardless_of_insertion_order() {
    let dag = Dag::from_edges(
        7,
        [
            (n(3), n(6)),
            (n(3), n(0)),
            (n(3), n(5)),
            (n(4), n(1)),
            (n(2), n(1)),
            (n(5), n(1)),
        ],
    )
    .unwrap();
    assert_eq!(dag.children(n(3)).collect::<Vec<_>>(), [n(0), n(5), n(6)]);
    assert_eq!(dag.parents(n(1)).collect::<Vec<_>>(), [n(2), n(4), n(5)]);
}

#[test]
fn len_and_is_empty() {
    let mut dag = Dag::new();
    assert!(dag.is_empty());
    assert_eq!(dag.add_node(), n(0));
    assert_eq!(dag.add_node(), n(1));
    assert_eq!(dag.len(), 2);
    assert!(!dag.is_empty());
}

#[test]
fn ancestors_and_descendants_of_a_diamond() {
    let dag = diamond();
    assert_eq!(dag.ancestors([n(3)]), (0..4).map(n).collect());
    assert_eq!(dag.ancestors([n(1)]), [n(0), n(1)].into());
    assert_eq!(dag.ancestors([n(1), n(2)]), [n(0), n(1), n(2)].into());
    assert_eq!(dag.descendants([n(0)]), (0..4).map(n).collect());
    assert_eq!(dag.descendants([n(2)]), [n(2), n(3)].into());
    assert_eq!(dag.ancestors([]), BTreeSet::new());
}

#[test]
fn ancestors_and_descendants_of_a_deep_layered_diamond() {
    let (dag, root, sink) = layered_diamond(20);
    assert_eq!(dag.len(), 42);
    assert_eq!(dag.ancestors([sink]).len(), 42);
    assert_eq!(dag.descendants([root]).len(), 42);
    assert_eq!(dag.ancestors([root]), [root].into());
    assert_eq!(dag.descendants([sink]), [sink].into());
}

#[test]
fn ready_follows_a_diamond_as_nodes_complete() {
    let dag = diamond();
    let mut done = BTreeSet::new();
    let ready = |done: &BTreeSet<Node>| dag.ready(done).collect::<Vec<_>>();
    assert_eq!(ready(&done), [n(0)]);
    done.insert(n(0));
    assert_eq!(ready(&done), [n(1), n(2)]);
    done.insert(n(2));
    assert_eq!(ready(&done), [n(1)]);
    done.insert(n(1));
    assert_eq!(ready(&done), [n(3)]);
    done.insert(n(3));
    assert_eq!(ready(&done), []);
}

#[test]
fn topological_order_is_valid_and_deterministic_on_random_dags() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..200 {
        let (count, mut edge_list) = random_dag(&mut rng);
        let dag = Dag::from_edges(count, edge_list.iter().copied()).unwrap();
        let order: Vec<Node> = dag.topological().collect();

        let mut position = vec![usize::MAX; count];
        for (i, node) in order.iter().enumerate() {
            position[node.index()] = i;
        }
        assert!(
            position.iter().all(|&p| p < count),
            "every node exactly once"
        );
        for (parent, child) in edges(&dag) {
            assert!(position[parent.index()] < position[child.index()]);
        }

        let mut done = BTreeSet::new();
        let lowest_ready_first: Vec<Node> = (0..count)
            .map(|_| {
                let next = dag.ready(&done).next().unwrap();
                done.insert(next);
                next
            })
            .collect();
        assert_eq!(order, lowest_ready_first);

        rng.shuffle(&mut edge_list);
        let rebuilt = Dag::from_edges(count, edge_list).unwrap();
        assert_eq!(rebuilt.topological().collect::<Vec<_>>(), order);
    }
}

#[test]
fn random_dags_reject_every_reversed_path() {
    let mut rng = Rng(42);
    for _ in 0..50 {
        let (count, edge_list) = random_dag(&mut rng);
        let mut dag = Dag::from_edges(count, edge_list).unwrap();
        let before = edges(&dag);
        for node in 0..count {
            for ancestor in dag.ancestors([n(node)]) {
                assert_eq!(
                    dag.add_edge(n(node), ancestor),
                    Err(WouldCycle {
                        parent: n(node),
                        child: ancestor
                    })
                );
            }
        }
        assert_eq!(edges(&dag), before);
    }
}

#[test]
fn subgraph_renumbers_and_keeps_edges_between_kept_nodes() {
    // 0 -> 1 -> 3 -> 4, 0 -> 2 -> 4
    let dag = Dag::from_edges(
        5,
        [
            (n(0), n(1)),
            (n(1), n(3)),
            (n(3), n(4)),
            (n(0), n(2)),
            (n(2), n(4)),
        ],
    )
    .unwrap();
    let (sub, old) = dag.subgraph([n(4), n(0), n(2), n(3), n(0)]);
    assert_eq!(old, [n(0), n(2), n(3), n(4)]);
    assert_eq!(sub.len(), 4);
    assert_eq!(edges(&sub), [(n(0), n(1)), (n(1), n(3)), (n(2), n(3))]);

    let (empty, old) = dag.subgraph([]);
    assert!(empty.is_empty());
    assert_eq!(old, Vec::new());
}

#[test]
fn walk_ancestors_yields_each_node_once_on_a_deep_layered_diamond() {
    let (dag, root, sink) = layered_diamond(20);
    let walked: Vec<Node> = dag.walk_ancestors([sink]).collect();
    assert_eq!(walked.len(), 42);
    assert_eq!(walked.first(), Some(&sink));
    assert_eq!(walked.last(), Some(&root));
    assert_eq!(walked.iter().copied().collect::<BTreeSet<_>>().len(), 42);
}

#[test]
fn walk_ancestors_starts_with_the_given_nodes() {
    let dag = diamond();
    let walked: Vec<Node> = dag.walk_ancestors([n(2), n(1), n(2)]).collect();
    assert_eq!(walked, [n(2), n(1), n(0)]);
}

#[test]
fn prune_stops_the_descent_on_a_chain() {
    let dag = Dag::from_edges(5, (0..4).map(|i| (n(i), n(i + 1)))).unwrap();
    let full: Vec<Node> = dag.walk_ancestors([n(4)]).collect();
    assert_eq!(full, [n(4), n(3), n(2), n(1), n(0)]);

    let mut walk = dag.walk_ancestors([n(4)]);
    walk.prune();
    let mut pruned = Vec::new();
    while let Some(node) = walk.next() {
        pruned.push(node);
        if node == n(2) {
            walk.prune();
            walk.prune();
        }
    }
    assert_eq!(pruned, [n(4), n(3), n(2)]);
}

#[test]
fn prune_only_skips_the_pruned_nodes_parents() {
    let dag = diamond();
    let mut walk = dag.walk_ancestors([n(3)]);
    assert_eq!(walk.next(), Some(n(3)));
    assert_eq!(walk.next(), Some(n(1)));
    walk.prune();
    assert_eq!(walk.next(), Some(n(2)));
    assert_eq!(walk.next(), Some(n(0)));
    assert_eq!(walk.next(), None);
}

#[test]
#[should_panic(expected = "node 2 is not in this graph of 2 nodes")]
fn unknown_node_panics() {
    let mut dag = Dag::with_nodes(2);
    let _ = dag.add_edge(n(0), n(2));
}

#[test]
fn contains_and_nodes_cover_the_dense_indices() {
    let dag = Dag::with_nodes(3);
    assert_eq!(dag.nodes().collect::<Vec<_>>(), [n(0), n(1), n(2)]);
    assert!(dag.contains(n(2)));
    assert!(!dag.contains(n(3)));
    assert_eq!(Dag::new().nodes().count(), 0);
}

#[test]
fn edges_are_ascending_and_match_has_edge() {
    let dag = Dag::from_edges(4, [(n(2), n(3)), (n(0), n(2)), (n(1), n(3)), (n(0), n(1))]).unwrap();
    assert_eq!(
        edges(&dag),
        [(n(0), n(1)), (n(0), n(2)), (n(1), n(3)), (n(2), n(3))]
    );
    for parent in dag.nodes() {
        for child in dag.nodes() {
            assert_eq!(
                dag.has_edge(parent, child),
                edges(&dag).contains(&(parent, child))
            );
        }
    }
}

#[test]
#[should_panic(expected = "node 5 is not in this graph of 4 nodes")]
fn has_edge_panics_on_an_unknown_node() {
    let _ = diamond().has_edge(n(0), n(5));
}

#[test]
fn walk_descendants_yields_each_node_once_on_a_deep_layered_diamond() {
    let (dag, root, sink) = layered_diamond(20);
    let walked: Vec<Node> = dag.walk_descendants([root]).collect();
    assert_eq!(walked.len(), 42);
    assert_eq!(walked.first(), Some(&root));
    assert_eq!(walked.last(), Some(&sink));
    assert_eq!(walked.iter().copied().collect::<BTreeSet<_>>().len(), 42);
}

#[test]
fn prune_only_skips_the_pruned_nodes_children() {
    let dag = diamond();
    let mut walk = dag.walk_descendants([n(0)]);
    assert_eq!(walk.next(), Some(n(0)));
    assert_eq!(walk.next(), Some(n(1)));
    walk.prune();
    assert_eq!(walk.next(), Some(n(2)));
    assert_eq!(walk.next(), Some(n(3)));
    assert_eq!(walk.next(), None);
}

#[test]
fn edge_count_tracks_additions_duplicates_and_rejected_cycles() {
    let empty = Dag::new();
    assert_eq!(empty.edge_count(), 0);

    let mut dag = Dag::with_nodes(3);
    assert_eq!(dag.edge_count(), 0);

    dag.add_edge(n(0), n(1)).unwrap();
    assert_eq!(dag.edge_count(), 1);
    dag.add_edge(n(1), n(2)).unwrap();
    assert_eq!(dag.edge_count(), 2);

    // Duplicate edge leaves count unchanged.
    dag.add_edge(n(0), n(1)).unwrap();
    assert_eq!(dag.edge_count(), 2);

    // Rejected cycle-closing edge leaves count unchanged.
    assert_eq!(
        dag.add_edge(n(2), n(0)),
        Err(WouldCycle {
            parent: n(2),
            child: n(0)
        })
    );
    assert_eq!(dag.edge_count(), 2);
}

#[test]
fn edge_count_matches_edges_count_across_graphs() {
    let dag = diamond();
    assert_eq!(dag.edge_count(), dag.edges().count());

    let (sub, _) = dag.subgraph([n(0), n(1), n(3)]);
    assert_eq!(sub.edge_count(), sub.edges().count());

    let (empty_sub, _) = dag.subgraph([]);
    assert_eq!(empty_sub.edge_count(), 0);
    assert_eq!(empty_sub.edge_count(), empty_sub.edges().count());

    let mut rng = Rng(0x517c_c1b7_2722_0a95);
    for _ in 0..100 {
        let (count, edge_list) = random_dag(&mut rng);
        let random = Dag::from_edges(count, edge_list).unwrap();
        assert_eq!(random.edge_count(), random.edges().count());
    }
}

#[test]
fn parent_and_child_count_match_neighbors() {
    let dag = diamond();
    assert_eq!(
        dag.nodes().map(|v| dag.parent_count(v)).collect::<Vec<_>>(),
        [0, 1, 1, 2]
    );
    assert_eq!(
        dag.nodes().map(|v| dag.child_count(v)).collect::<Vec<_>>(),
        [2, 1, 1, 0]
    );

    let dup = Dag::from_edges(2, [(n(0), n(1)), (n(0), n(1))]).unwrap();
    assert_eq!(dup.parent_count(n(0)), 0);
    assert_eq!(dup.parent_count(n(1)), 1);
    assert_eq!(dup.child_count(n(0)), 1);
    assert_eq!(dup.child_count(n(1)), 0);

    let isolated = Dag::with_nodes(3);
    for node in isolated.nodes() {
        assert_eq!(isolated.parent_count(node), 0);
        assert_eq!(isolated.child_count(node), 0);
    }

    let mut rng = Rng(0x517c_c1b7_2722_0a95);
    for _ in 0..200 {
        let (count, edge_list) = random_dag(&mut rng);
        let dag = Dag::from_edges(count, edge_list).unwrap();
        for node in dag.nodes() {
            assert_eq!(dag.parent_count(node), dag.parents(node).count());
            assert_eq!(dag.child_count(node), dag.children(node).count());
        }
    }
}

#[test]
#[should_panic(expected = "node 4 is not in this graph of 4 nodes")]
fn parent_count_panics_on_an_unknown_node() {
    let _ = diamond().parent_count(n(4));
}

#[test]
#[should_panic(expected = "node 4 is not in this graph of 4 nodes")]
fn child_count_panics_on_an_unknown_node() {
    let _ = diamond().child_count(n(4));
}

#[test]
fn roots_and_leaves_cover_boundary_nodes_in_ascending_order() {
    let empty = Dag::new();
    assert_eq!(empty.roots().count(), 0);
    assert_eq!(empty.leaves().count(), 0);

    let isolated = Dag::with_nodes(3);
    assert_eq!(isolated.roots().collect::<Vec<_>>(), [n(0), n(1), n(2)]);
    assert_eq!(isolated.leaves().collect::<Vec<_>>(), [n(0), n(1), n(2)]);

    let chain = Dag::from_edges(3, [(n(0), n(1)), (n(1), n(2))]).unwrap();
    assert_eq!(chain.roots().collect::<Vec<_>>(), [n(0)]);
    assert_eq!(chain.leaves().collect::<Vec<_>>(), [n(2)]);

    let dag = diamond();
    assert_eq!(dag.roots().collect::<Vec<_>>(), [n(0)]);
    assert_eq!(dag.leaves().collect::<Vec<_>>(), [n(3)]);

    let disconnected = Dag::from_edges(4, [(n(3), n(1)), (n(2), n(0))]).unwrap();
    assert_eq!(disconnected.roots().collect::<Vec<_>>(), [n(2), n(3)]);
    assert_eq!(disconnected.leaves().collect::<Vec<_>>(), [n(0), n(1)]);

    let mut rng = Rng(0x243f_6a88_85a3_08d3);
    for _ in 0..200 {
        let (count, edge_list) = random_dag(&mut rng);
        let dag = Dag::from_edges(count, edge_list).unwrap();
        let expected_roots: Vec<Node> = dag.nodes().filter(|&v| dag.parent_count(v) == 0).collect();
        let expected_leaves: Vec<Node> = dag.nodes().filter(|&v| dag.child_count(v) == 0).collect();
        assert_eq!(dag.roots().collect::<Vec<_>>(), expected_roots);
        assert_eq!(dag.leaves().collect::<Vec<_>>(), expected_leaves);
    }
}

#[test]
fn path_to_self_returns_single_node() {
    let dag = diamond();
    for node in dag.nodes() {
        assert_eq!(dag.path(node, node), Some(vec![node]));
    }
}

#[test]
fn path_returns_none_when_unreachable() {
    // 0 -> 1, and node 2 is disconnected.
    let dag = Dag::from_edges(3, [(n(0), n(1))]).unwrap();
    assert_eq!(dag.path(n(1), n(0)), None);
    assert_eq!(dag.path(n(0), n(2)), None);
    assert_eq!(dag.path(n(2), n(1)), None);
}

#[test]
fn path_follows_direct_edge() {
    let dag = diamond();
    assert_eq!(dag.path(n(0), n(1)), Some(vec![n(0), n(1)]));
    assert_eq!(dag.path(n(2), n(3)), Some(vec![n(2), n(3)]));
}

#[test]
fn path_prefers_shorter_path_over_smaller_first_step() {
    // 0 -> 1 -> 2 -> 4 (length 4) vs 0 -> 3 -> 4 (length 3)
    let dag = Dag::from_edges(
        5,
        [
            (n(0), n(1)),
            (n(1), n(2)),
            (n(2), n(4)),
            (n(0), n(3)),
            (n(3), n(4)),
        ],
    )
    .unwrap();
    assert_eq!(dag.path(n(0), n(4)), Some(vec![n(0), n(3), n(4)]));
}

#[test]
fn path_breaks_equal_length_ties_lexicographically_regardless_of_insertion_order() {
    // 0 -> 1 -> 4 -> 5 vs 0 -> 2 -> 3 -> 5
    let forward = [
        (n(0), n(1)),
        (n(1), n(4)),
        (n(4), n(5)),
        (n(0), n(2)),
        (n(2), n(3)),
        (n(3), n(5)),
    ];
    let reversed: Vec<_> = forward.iter().copied().rev().collect();
    for edge_list in [forward.as_slice(), reversed.as_slice()] {
        let dag = Dag::from_edges(6, edge_list.iter().copied()).unwrap();
        assert_eq!(dag.path(n(0), n(5)), Some(vec![n(0), n(1), n(4), n(5)]));
    }
}

#[test]
fn path_on_deep_layered_diamond_breaks_ties_ascending() {
    let (dag, root, sink) = layered_diamond(20);
    let expected: Vec<Node> = std::iter::once(root)
        .chain((0..20).map(|i| n(2 * i + 1)))
        .chain(std::iter::once(sink))
        .collect();
    assert_eq!(expected.len(), 22);
    assert_eq!(dag.path(root, sink), Some(expected));
}

#[test]
fn path_explains_cycle_rejection_on_random_dags() {
    let mut rng = Rng(99);
    for _ in 0..50 {
        let (count, edge_list) = random_dag(&mut rng);
        let mut dag = Dag::from_edges(count, edge_list).unwrap();
        for u in 0..count {
            for v in 0..count {
                if let Err(WouldCycle { parent, child }) = dag.add_edge(n(u), n(v)) {
                    let path = dag.path(child, parent).expect("cycle must have a path");
                    assert_eq!(path.first(), Some(&child));
                    assert_eq!(path.last(), Some(&parent));
                    for pair in path.windows(2) {
                        assert!(dag.has_edge(pair[0], pair[1]));
                    }
                }
            }
        }
    }
}

#[test]
#[should_panic(expected = "node 4 is not in this graph of 4 nodes")]
fn path_panics_on_unknown_from() {
    let _ = diamond().path(n(4), n(0));
}

#[test]
#[should_panic(expected = "node 4 is not in this graph of 4 nodes")]
fn path_panics_on_unknown_to() {
    let _ = diamond().path(n(0), n(4));
}

#[test]
#[should_panic(expected = "node 4 is not in this graph of 4 nodes")]
fn path_panics_on_unknown_self_path() {
    let _ = diamond().path(n(4), n(4));
}

#[test]
fn layers_of_empty_graph_is_empty() {
    let dag = Dag::new();
    assert_eq!(dag.layers(), Vec::<Vec<Node>>::new());
}

#[test]
fn layers_of_isolated_nodes_is_single_wave() {
    let dag = Dag::from_edges(3, []).unwrap();
    assert_eq!(dag.layers(), vec![vec![n(0), n(1), n(2)]]);
}

#[test]
fn layers_of_chain_has_one_node_per_layer() {
    let dag = Dag::from_edges(4, [(n(0), n(1)), (n(1), n(2)), (n(2), n(3))]).unwrap();
    assert_eq!(
        dag.layers(),
        vec![vec![n(0)], vec![n(1)], vec![n(2)], vec![n(3)]]
    );
}

#[test]
fn layers_of_diamond() {
    let dag = diamond();
    assert_eq!(dag.layers(), vec![vec![n(0)], vec![n(1), n(2)], vec![n(3)]]);
}

#[test]
fn layers_respects_transitive_edge() {
    let dag = Dag::from_edges(3, [(n(0), n(1)), (n(0), n(2)), (n(1), n(2))]).unwrap();
    assert_eq!(dag.layers(), vec![vec![n(0)], vec![n(1)], vec![n(2)]]);
}

#[test]
fn layers_handles_out_of_order_labels_and_disconnected_components() {
    let dag = Dag::from_edges(4, [(n(2), n(0)), (n(1), n(0))]).unwrap();
    assert_eq!(dag.layers(), vec![vec![n(1), n(2), n(3)], vec![n(0)]]);
}

#[test]
fn layers_matches_ready_waves_and_is_order_invariant_on_random_dags() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..200 {
        let (count, mut edge_list) = random_dag(&mut rng);
        let dag = Dag::from_edges(count, edge_list.iter().copied()).unwrap();
        let layers = dag.layers();

        let mut done = BTreeSet::new();
        let mut expected_waves = Vec::new();
        while done.len() < count {
            let wave: Vec<Node> = dag.ready(&done).collect();
            assert_ne!(wave, [] as [Node; 0]);
            done.extend(wave.iter().copied());
            expected_waves.push(wave);
        }
        assert_eq!(layers, expected_waves);

        rng.shuffle(&mut edge_list);
        let rebuilt = Dag::from_edges(count, edge_list).unwrap();
        assert_eq!(rebuilt.layers(), layers);
    }
}
