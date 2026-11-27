use std::collections::{HashMap, HashSet};

advent_of_code::solution!(11);

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Device<'a>(&'a str);

fn find_paths<'b>(
    current: Device<'b>,
    map: &HashMap<Device<'b>, HashSet<Device<'b>>>,
    seen: &mut HashSet<Device<'b>>,
    total_paths: &mut usize,
) {
    if Device("out") == current {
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
    for output in outputs {
        find_paths(*output, map, &mut new_seen, total_paths);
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
    let paths = find_paths(Device("you"), &device_map, &mut seen, &mut total_paths);

    Some(total_paths as u64)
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
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
