use std::collections::{HashMap, HashSet};

advent_of_code::solution!(11);

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
struct Device<'a>(&'a str);

fn find_paths<'b>(
    current: Device<'b>,
    map: &HashMap<Device<'b>, HashSet<Device<'b>>>,
    seen: &mut HashSet<Device<'b>>,
    total_paths: &mut usize,
    path_must_contain: &mut HashMap<Device<'b>, usize>,
) {
    if Device("out") == current {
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
        find_paths(
            *output,
            map,
            &mut new_seen,
            total_paths,
            &mut new_path_must_contain,
        );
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

    let mut total_paths = 0;
    let mut seen = HashSet::new();
    let mut path_must_contain = HashMap::new();

    find_paths(
        Device("you"),
        &device_map,
        &mut seen,
        &mut total_paths,
        &mut path_must_contain,
    );

    Some(total_paths as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let device_map = parse(input);

    let mut total_paths = 0;
    let mut seen = HashSet::new();
    let mut path_must_contain = HashMap::new();
    path_must_contain.insert(Device("dac"), 0);
    path_must_contain.insert(Device("fft"), 0);

    find_paths(
        Device("svr"),
        &device_map,
        &mut seen,
        &mut total_paths,
        &mut path_must_contain,
    );

    Some(total_paths as u64)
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
