advent_of_code::solution!(4);

use std::collections::HashSet;

fn minimum_instructions(barcode: &str) -> Result<usize, String> {
    // println!("For barcode {}", barcode);

    let mut p = 1;
    while p <= barcode.len() {
        let mut columns: Vec<Vec<_>> = vec![Vec::new(); p];

        for (i, ch) in barcode.chars().enumerate() {
            columns[i % p].push(ch);
        }

        //        print!(
        //            "Columns
        //        {:?}
        //        for case p = {}
        //
        //       ",
        //            columns, p
        //        );

        let is_solution = columns
            .into_iter()
            .map(|column| {
                let unqiue_chars = column.into_iter().collect::<HashSet<_>>();
                let l = unqiue_chars.len();

                // Either it's 2 because it's a single character and a wildcard or it's 1 because it's 1 because it's a single value
                l == 1 || (l == 2 && unqiue_chars.contains(&'?'))
            })
            .all(|b| b);

        if is_solution {
            return Ok(p);
        } else {
            p += 1;
        }
    }

    Err(format!("No solution found for barcode {barcode}"))
}

pub fn part_one(input: &str) -> Option<u64> {
    let result = input
        .lines()
        .map(|barcode| minimum_instructions(barcode))
        .sum::<Result<usize, _>>()
        .expect("A barcode failed");

    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let result = input
        .lines()
        .collect()
        .map(|barcode| minimum_instructions(barcode))
        .sum::<Result<usize, _>>()
        .expect("A barcode failed");

    Some(result as u64)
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
    fn test_minimum_instructions() {
        let cases = vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("r?g", 3),
        ];

        for (barcode, expected) in cases {
            let result = minimum_instructions(barcode);
            assert_eq!(result, Ok(expected), "Case {} failed", barcode);
        }
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }
}
