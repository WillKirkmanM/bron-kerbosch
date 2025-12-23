use std::collections::{HashMap, HashSet};

// Type alias for readability
type Node = usize;
type Graph = HashMap<Node, HashSet<Node>>;

/// Finds all maximal cliques in the graph using the Bron-Kerbosch algorithm with pivoting.
pub fn find_maximal_cliques(graph: &Graph) -> Vec<HashSet<Node>> {
    let mut cliques = Vec::new();
    
    // R: Current clique (initially empty)
    let r: HashSet<Node> = HashSet::new();
    
    // P: Candidate nodes (initially all nodes in the graph)
    let p: HashSet<Node> = graph.keys().cloned().collect();
    
    // X: Excluded nodes (initially empty)
    let x: HashSet<Node> = HashSet::new();

    bron_kerbosch_pivot(r, p, x, graph, &mut cliques);
    
    cliques
}

fn bron_kerbosch_pivot(
    r: HashSet<Node>,
    mut p: HashSet<Node>,
    mut x: HashSet<Node>,
    graph: &Graph,
    cliques: &mut Vec<HashSet<Node>>,
) {
    // Base case: If P and X are both empty, R is a maximal clique
    if p.is_empty() && x.is_empty() {
        if !r.is_empty() {
            cliques.push(r);
        }
        return;
    }

    // Pivot Selection: Choose a pivot u from P U X that maximizes |P ∩ N(u)|.
    // This minimizes the number of recursive calls.
    let pivot = p.union(&x)
        .max_by_key(|&u| {
            // Calculate neighbors of u
            let neighbors = graph.get(u).unwrap();
            // Count how many neighbors are in P
            neighbors.intersection(&p).count()
        })
        .cloned()
        .unwrap(); // Unwrap is safe because P U X is not empty here

    // Get neighbors of the pivot to calculate P \ N(pivot)
    let pivot_neighbors = graph.get(&pivot).unwrap();

    // Iterate over v in P \ N(pivot)
    // We collect into a vector to avoid borrowing issues while mutating P
    let nodes_to_visit: Vec<Node> = p
        .difference(pivot_neighbors)
        .cloned()
        .collect();

    for v in nodes_to_visit {
        let v_neighbors = graph.get(&v).unwrap();

        // New R: R U {v}
        let mut new_r = r.clone();
        new_r.insert(v);

        // New P: P ∩ N(v)
        let new_p: HashSet<Node> = p
            .intersection(v_neighbors)
            .cloned()
            .collect();

        // New X: X ∩ N(v)
        let new_x: HashSet<Node> = x
            .intersection(v_neighbors)
            .cloned()
            .collect();

        // Recursive call
        bron_kerbosch_pivot(new_r, new_p, new_x, graph, cliques);

        // Move v from P to X
        p.remove(&v);
        x.insert(v);
    }
}

fn main() {
    // Example Graph Setup
    // 0 --- 1
    // | \ / |
    // |  X  |
    // | / \ |
    // 3 --- 2 --- 4
    
    let mut graph: Graph = HashMap::new();
    
    // Helper to add undirected edges
    fn add_edge(g: &mut Graph, u: Node, v: Node) {
        g.entry(u).or_default().insert(v);
        g.entry(v).or_default().insert(u);
    }

    add_edge(&mut graph, 0, 1);
    add_edge(&mut graph, 0, 2);
    add_edge(&mut graph, 0, 3);
    add_edge(&mut graph, 1, 2);
    add_edge(&mut graph, 1, 3);
    add_edge(&mut graph, 2, 3);
    add_edge(&mut graph, 2, 4);

    println!("Graph created with {} nodes.", graph.len());

    let cliques = find_maximal_cliques(&graph);

    println!("Found {} maximal cliques:", cliques.len());
    for (i, clique) in cliques.iter().enumerate() {
        // Sort for consistent output display
        let mut nodes: Vec<_> = clique.iter().collect();
        nodes.sort();
        println!("Clique {}: {:?}", i + 1, nodes);
    }
}
