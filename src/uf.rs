use std::collections::HashSet;

pub struct UnionFind {
    pub uf: Vec<HashSet<i32>>,
    pub size: usize,
}

impl UnionFind {
    pub fn new(size: i32) -> Self {
        let mut uf_vec: Vec<HashSet<i32>> = vec![HashSet::new(); size as usize];
        for i in 0..size {
            uf_vec[i as usize].insert(i);
        }
        Self {
            uf: uf_vec,
            size: size as usize,
        }
    }

    pub fn find(&self, x: i32) -> Option<i32> {
        for (i, set) in self.uf.iter().enumerate() {
            if set.contains(&x) {
                return Some(i as i32);
            }
        }
        return None;
    }

    pub fn union(&mut self, set1: i32, set2: i32) {
        let set2 = std::mem::take(&mut self.uf[set2 as usize]);
        let set1 = &mut self.uf[set1 as usize];

        set1.extend(set2);
        self.size -= 1;
    }

    pub fn get(&self, set: i32) -> &HashSet<i32> {
        return &self.uf[set as usize];
    }
}
