use std::collections::{HashMap, HashSet};

use itertools::Itertools;

advent_of_code::solution!(11);

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
struct Device<'a>(&'a str);

trait PathCounter {
    fn count_paths(
        &self,
        map: &HashMap<Device, HashSet<Device>>,
        source: Device,
        sink: Device,
        path_must_contain: Vec<Device>,
    ) -> usize;
}

struct TranverseEveryPath;

impl TranverseEveryPath {
    /// The way this implementation works is that it starts at current, and recursively explores the
    /// different paths of the tree. It keeps track of nodes that have been seen already so that it
    /// doesnt go down paths it's already been down.
    ///
    /// This implementation is sufficient for part one, but is insufficient for part two, because it
    /// takes too long to run.
    ///
    /// Things to note:
    ///     - `seen` and `path_must_contain` get cloned for every step
    ///     - the same node gets re-explored multiples times, from scratch, every time a different path
    ///     reaches it, event though the number of paths from a given node to "out" is always the same.
    fn find_paths<'b>(
        &self,
        current: Device<'b>,
        map: &HashMap<Device<'b>, HashSet<Device<'b>>>,
        sink: Device<'b>,
        seen: &mut HashSet<Device<'b>>,
        total_paths: &mut usize,
        path_must_contain: &mut HashMap<Device<'b>, usize>,
    ) {
        if sink == current {
            if !path_must_contain.values().all(|v| *v == 1) {
                return;
            }

            *total_paths += 1;
            return;
        }

        if seen.contains(&current) {
            return;
        }

        seen.insert(current);

        let Some(outputs) = map.get(&current) else {
            return;
        };

        let mut new_seen = seen.clone();

        path_must_contain.entry(current).and_modify(|v| *v += 1);

        let mut new_path_must_contain = path_must_contain.clone();

        for output in outputs {
            self.find_paths(
                *output,
                map,
                sink,
                &mut new_seen,
                total_paths,
                &mut new_path_must_contain,
            );
        }
    }
}

impl PathCounter for TranverseEveryPath {
    fn count_paths(
        &self,
        map: &HashMap<Device, HashSet<Device>>,
        source: Device,
        sink: Device,
        path_must_contain: Vec<Device>,
    ) -> usize {
        let mut total_paths = 0;
        let mut seen = HashSet::new();
        let mut counts = HashMap::new();

        for &device in &path_must_contain {
            counts.insert(device, 0);
        }

        self.find_paths(source, map, sink, &mut seen, &mut total_paths, &mut counts);

        total_paths
    }
}

struct MemoizedPathCounter;

impl MemoizedPathCounter {
    /// This is the second implementation the key to the implementation to be used here is to
    /// realize that the map of `Device`s is actually a DAG, this means the number of ways to get
    /// from any node to "out" only depends on that node, and it doesnt change. As a result, we can
    /// compute the number of paths from each node to "out" once
    fn count_paths_using_memo<'c>(
        &self,
        map: &HashMap<Device<'c>, HashSet<Device<'c>>>,
        source: Device<'c>,
        sink: Device<'c>,
        memo: &mut HashMap<Device<'c>, usize>,
    ) -> usize {
        if source == sink {
            return 1;
        }

        if let Some(&count) = memo.get(&source) {
            return count;
        }

        let total = match map.get(&source) {
            Some(outputs) => outputs
                .iter()
                .map(|&output| self.count_paths_using_memo(map, output, sink, memo))
                .sum(),
            None => return 0,
        };

        memo.insert(source, total);

        total
    }
}

impl PathCounter for MemoizedPathCounter {
    fn count_paths(
        &self,
        map: &HashMap<Device, HashSet<Device>>,
        source: Device,
        sink: Device,
        path_must_contain: Vec<Device>,
    ) -> usize {
        if path_must_contain.is_empty() {
            return self.count_paths_using_memo(map, source, sink, &mut HashMap::new());
        }

        path_must_contain
            .iter()
            .copied()
            .permutations(path_must_contain.len())
            .map(|p| {
                let first = p[0];
                let last = p[p.len() - 1];

                let middle: usize = p
                    .windows(2)
                    .map(|w| self.count_paths_using_memo(map, w[0], w[1], &mut HashMap::new()))
                    .product();

                self.count_paths_using_memo(map, source, first, &mut HashMap::new())
                    * middle
                    * self.count_paths_using_memo(map, last, sink, &mut HashMap::new())
            })
            .sum()
    }
}

fn parse(input: &str) -> HashMap<Device, HashSet<Device>> {
    input
        .lines()
        .map(|l| l.split_once(":").expect("line missing :"))
        .fold(HashMap::new(), |mut acc, x| {
            acc.insert(
                Device(x.0),
                x.1.split_whitespace()
                    .map(|s| Device(s))
                    .collect::<HashSet<Device>>(),
            );

            acc
        })
}

pub fn part_one(input: &str) -> Option<u64> {
    let device_map = parse(input);

    let path_counter = TranverseEveryPath;

    let count = path_counter.count_paths(&device_map, Device("you"), Device("out"), vec![]);

    Some(count as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let device_map = parse(input);

    let path_counter = MemoizedPathCounter;

    let count = path_counter.count_paths(
        &device_map,
        Device("svr"),
        Device("out"),
        vec![Device("dac"), Device("fft")],
    );

    Some(count as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2));
    }
}
