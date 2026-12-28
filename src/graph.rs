use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct SimpleGraph {
    edges: Vec<Vec<(u64, usize)>>,
}

impl SimpleGraph {
    pub fn new(n: usize) -> Self {
        Self {
            edges: vec![Vec::new(); n],
        }
    }

    pub fn add_edge(&mut self, from: usize, to: usize, distance: u64) {
        self.edges[from].push((distance, to));
    }

    //dijsktra to all nodes
    pub fn shortest_paths(&self, from: usize) -> Vec<u64> {
        //init
        let mut distances: Vec<u64> = vec![u64::MAX; self.edges.len()];
        let mut finished: Vec<bool> = vec![false; self.edges.len()];
        distances[from] = 0;
        finished[from] = true;

        let mut q: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();

        for edge in self.edges[from].iter() {
            q.push(Reverse(*edge));
            distances[edge.1] = edge.0;
        }

        while let Some(Reverse((d, n))) = q.pop() {
            if d != distances[n] {
                continue;
            }

            finished[n] = true;
            for (nd, nn) in self.edges[n].iter() {
                let new_distance = d + nd;
                if new_distance < distances[*nn] {
                    distances[*nn] = new_distance;
                    q.push(Reverse((new_distance, *nn)));
                }
            }
        }
        distances
    }
}
