advent_of_code::solution!(1);

use std::cmp::Reverse;
use std::collections::HashMap;

enum Frequency {
    Most,
    Least,
}

fn solve(input: &str, freq: Frequency) -> u64 {
    let counts =
        input
            .lines()
            .map(|l| l.parse::<u64>().unwrap())
            .fold(HashMap::new(), |mut acc, x| {
                *acc.entry(x).or_insert(0) += 1;
                acc
            });

    let mut entries = counts.iter().collect::<Vec<(&u64, &i32)>>();

    entries.sort_by(|(_, count1), (_, count2)| match freq {
        Frequency::Most => count2.cmp(count1),
        Frequency::Least => count1.cmp(count2),
    });

    entries.into_iter().take(3).map(|(&k, _)| k).product()
}

pub fn part_one(input: &str) -> Option<u64> {
    let result = solve(input, Frequency::Most);

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let result = solve(input, Frequency::Least);

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
