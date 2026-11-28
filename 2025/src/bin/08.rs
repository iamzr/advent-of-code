use std::{collections::HashMap, ops::Sub};

advent_of_code::solution!(8);

struct Position {
    x: u64,
    y: u64,
    z: u64,
}

impl Position {
    fn distance(&self, other: &Position) -> f64 {
        (((self.x - other.x) ^ 2 + (self.y - other.y) ^ 2 + (self.z - other.z) ^ 2) as f64).sqrt()
    }
}

impl Sub for Position {
    type Output = Position;

    fn sub(self, rhs: Self) -> Self::Output {
        Position {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

trait UnionFind<T> {
    // Find the representative (root) of the set that includes element i
    fn find(&self) -> usize;

    // Unite (merge) the set that includes elemetn i and the ste that includes element j
    fn unite(&self, i: T, j: T) -> None;
}

struct DisjoinSet<T> {
    parents: HashMap<T, T>,
}

impl DisjoinSet<T> {
    fn new(points: &Vec<T>) -> Self {
        let mut parents = HashMap::new();

        for i in points {
            parents.insert(i, i);
        }

        DisjointSet { parents }
    }

    fn find(&self, point: T) {
        // If i itself is root or representative
        if self.parent[i] == i {
            i
        }

        self.find(self.parent.i)
    }

    pub fn find_representative() {

    }
}

impl UnionFind for DisjointSet {

    fn unchecked_unite(&self, i: T, i: T) {
        // Representative of the set containing i
        let i_rep = self.find(i);

        // Representative of the set containing i
        let j_rep = self.find(j);

        // Make the representative of i's set
        // be the representative of j's set
        self.parent[i_rep] = j_rep;
    }
}



/// Using Kruskals Algorithm here to find the MSF.
///
/// Steps:
/// 1. sort all edges by weight
/// 2. initialize each vertex as its own set
fn kruskals(weights: &mut Vec<(f64, Position, Position)>, connection_limit: usize) {
    // 1. Sort all edges in non-decreasing order by weight
    weights.sort_by(|a, b| a.0.total_cmp(&b.0));

    // 2. For the smallest edge, check to see if it forms a cycle.
    // If not, include edge.
    let disjoint_set = DisjoinSet::new();

    while count <= connection_limit {
        for (weight, box_1, box_2 ) in weights {
            if disjoint_set.find(box_1) != disjoint_set.find(box_2) {
                disjoint_set.unite(box_1, box_2);
                count += 1;
            }
        }

    }

    disjoint_set
}

fn parse(input: &str) {
    boxes: Vec<Position> = input
        .lines()
        .map(|l| {
            let mut parts = l.splitn(2, ",").map(|n| n.parse::<u64>().unwrap());

            return Position {
                x: parts.next().unwrap(),
                y: parts.next().unwrap(),
                z: parts.next().unwrap(),
            };
        })
        .collect()
}

/// For this problem we are required to find the minimum spanning
/// forest of the vertices provided.
pub fn part_one(input: &str) -> Option<u64> {
    let boxes = parse(input);

    let mut weights = vec![];
    for i in 0..boxes.len() {
        for j in 0..i {
            let weight = boxes[j].distance(&boxes[i]);

            weights.push((weight, &boxes[i], &boxes[j]));
        }
    }

    let dsu = kruskals(&mut weights, 1000);



    Some(0)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
