advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    println!("Test Input: {}", input);
    let path = vec!['r', 'o', 'y', 'g', 'b', 'v', 'r', 'o', 'y', 'g', 'b', 'v'];
    let mut total_length = 0;

    let mut start_block = 'r';

    let commands: Vec<char> = input.trim().chars().collect();
    for ele in commands {
        let mut iter = path.iter();
        if iter.position(|&c| c == start_block).is_some() {
            if let Some(steps_after_first) = iter.position(|&c| c == ele) {
                total_length = total_length + steps_after_first + 1;
            }
        }
        start_block = ele;
    }
    println!("Part 1 answer: {}", total_length);
    Some(total_length as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let example = advent_of_code::template::read_file("examples", DAY);
        let examples: Vec<&str> = example.lines().collect();

        assert_eq!(part_one(examples[0]), Some(11));
        assert_eq!(part_one(examples[1]), Some(30));
        assert_eq!(part_one(examples[2]), Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
