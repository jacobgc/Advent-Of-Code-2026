use advent_of_code::utils;
use itertools::Itertools;
advent_of_code::solution!(1);

fn sort_array_by_num_of_entries(input: Vec<i32>) -> Vec<i32> {
    let counts = input.into_iter().counts();

    let mut sorted_counts: Vec<(i32, usize)> = counts.into_iter().collect();
    sorted_counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    sorted_counts.into_iter().map(|(num, _count)| num).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let numbers: Vec<i32> = utils::files::convert_asci_to_integer_array(input);

    let sorted_counts = sort_array_by_num_of_entries(numbers);

    let top_three: Vec<i32> = sorted_counts.into_iter().take(3).collect();

    Some(top_three.iter().product::<i32>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers: Vec<i32> = utils::files::convert_asci_to_integer_array(input);

    let sorted_counts = sort_array_by_num_of_entries(numbers);

    let bottom_three: Vec<i32> = sorted_counts.into_iter().rev().take(3).collect();

    Some(bottom_three.iter().product::<i32>() as u64)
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
