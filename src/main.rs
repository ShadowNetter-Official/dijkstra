use prompted::input;
use fastrand;

#[derive(Debug, Clone)]
struct Node {
    index: usize,
    weight: u32,
}

fn main() {
    let graph = make_graph();
    let len = graph.len();

    fn get_cla(len: usize) -> (usize, usize) {
        let start = input!("Start Node Index: ");
        let start: usize = match start.parse() {
            Ok(start) => start,
            Err(_) => {
                println!("Invalid Input");
                return get_cla(len);
            }
        };

        let end = input!("End Node Index: ");
        let end: usize = match end.parse() {
            Ok(end) => end,
            Err(_) => {
                println!("Invalid Input");
                return get_cla(len);
            }
        };

        if start > len || end >= len {
            println!("Invalid Indexes");
            return get_cla(len);
        }

        return (start, end);
    }

    let (start, end) = get_cla(len);
    connections(&graph);

    match dijkstra(&graph, start, end) {
        Some((distance, path)) => {
            println!("Distance from Node {start} to Node {end} is {distance}");
            println!("Path:\n{path:?}");
        }
        None => println!("No path found"),
    }
}

fn make_graph() -> Vec<Vec<Node>> {
    fn input_count() -> usize {
        let count = input!("Node Count: ");
        let count: usize = match count.parse() {
            Ok(count) => count,
            Err(_) => {
                println!("Invalid Input");
                return input_count();
            }
        };
        return count;
    }

    let node_count = input_count();
    let mut graph: Vec<Vec<Node>> = vec![vec![]; node_count];

    // Create a simple linear connection
    for i in 0..node_count - 1 {
        let weight = fastrand::u32(1..=50);
        graph[i].push(Node { index: i + 1, weight });
        graph[i + 1].push(Node { index: i, weight }); // optional: undirected
    }

    // Add some extra random edges
    for i in 0..node_count {
        let extra_edges = fastrand::usize(0..=2);
        for _ in 0..extra_edges {
            let target = fastrand::usize(..node_count);
            if target != i && !graph[i].iter().any(|n| n.index == target) {
                let weight = fastrand::u32(1..=50);
                graph[i].push(Node { index: target, weight });
            }
        }
    }

    return graph;
}

fn connections(graph: &Vec<Vec<Node>>) {
    let mut nodes = 0;
    let mut connections = 0;

    for (index, _) in graph.iter().enumerate() {
        nodes += 1;
        for _ in &graph[index] {
            connections += 1;
        }
    }

    println!("{nodes} Nodes with {connections} Connections");
}

fn dijkstra(graph: &Vec<Vec<Node>>, start: usize, end: usize) -> Option<(u32, Vec<usize>)> {
    let len = graph.len();
    let mut dist = vec![u32::MAX; len];
    let mut visited = vec![false; len];
    let mut prev = vec![None; len];

    dist[start] = 0;

    for _ in 0..len {
        let mut node = None;
        let mut min_dist = u32::MAX;

        for i in 0..len {
            if !visited[i] && dist[i] < min_dist {
                min_dist = dist[i];
                node = Some(i);
            }
        }

        let node = match node {
            Some(node) => node,
            None => break,
        };

        if node == end {
            break;
        }

        visited[node] = true;

        for path in &graph[node] {
            let next = path.index;
            let weight = path.weight;
            let new_dist = dist[node].saturating_add(weight);

            if new_dist < dist[next] {
                dist[next] = new_dist;
                prev[next] = Some(node);
            }
        }
    }

    if dist[end] == u32::MAX {
        return None;
    }

    let mut path = Vec::new();
    let mut current = end;

    while let Some(prev_node) = prev[current] {
        path.push(current);
        current = prev_node;
    }

    path.push(start);
    path.reverse();

    return Some((dist[end], path));
}

