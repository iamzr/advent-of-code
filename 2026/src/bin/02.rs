use std::collections::HashMap;

advent_of_code::solution!(2);

/// Initial thoughts are to have a matrix, where one side is the current position and the other side
/// is the new position. Then to find the distance of one move to another you just find that
/// position on the matrix. You then just traverse this matrix and sum the distances to get the answer.
///
///  A better implementation is to map each of the letters to a number, and then the input is just
///  the difference between the two numbers. With the caviat that if the curren position and the new
///  one are the same then you + 6 for the distance, and again if the current position is bigger
///  than the next one you find the difference but again add 6.
pub fn part_one(input: &str) -> Option<u64> {
    let mut map = HashMap::new();
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let result = input
        .chars()
        .map(|c| map.get(&c).unwrap())
        .fold((0, 0), |(current_position, mut sum), &next_position| {
            let diff = (next_position as i64 - current_position as i64).rem_euclid(6);

            sum += if diff != 0 { diff } else { 6 };

            (next_position, sum)
        })
        .1 as u64;

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut map = HashMap::new();
    map.insert('r', 6);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut problem = input
        .chars()
        .map(|c| map.get(&c).unwrap())
        .collect::<Vec<_>>();
    problem.sort_by(|a, b| b.cmp(a));

    let result = problem
        .into_iter()
        .fold((0, 0), |(current_position, mut sum), &next_position| {
            let diff = (next_position as i64 - current_position as i64).rem_euclid(6);

            sum += if diff != 0 { diff } else { 6 };

            (next_position, sum)
        })
        .1 as u64;

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_additional_cases() {
        let cases = vec![("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

        for (case, expected) in cases {
            assert_eq!(
                part_one(case),
                Some(expected),
                "Failed for case {}, expected {}",
                case,
                expected
            );
        }
    }

    #[test]
    fn test_part_two() {
        let cases = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (case, expected) in cases {
            assert_eq!(
                part_two(case),
                Some(expected),
                "Failed for case {}, expected {}",
                case,
                expected
            );
        }
    }
}
