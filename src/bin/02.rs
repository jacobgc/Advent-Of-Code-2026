use std::collections::HashMap;
use advent_of_code::utils::print::debug_println;
advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    debug_println!("Test Input: {}", input);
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
    debug_println!("Part 1 answer: {}", total_length);
    Some(total_length as u64)
}

fn find_furthest_char(start_block: char, distance_map: &HashMap<char, Vec<char>>, available_commands: &Vec<char>) -> char{
    // Using the pre-generated distance_map, find the furthest character from the start_block that is still available in the commands list
    if let Some(possible_chars) = distance_map.get(&start_block) {
        for &c in possible_chars {
            if available_commands.contains(&c) {
                return c;
            }
        }
    }
    start_block
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut commands: Vec<char> = input.trim().chars().collect();
    let mut new_commands = Vec::new();
    let mut current_char = 'r';
    
    // Pre-generate a distance map for each colour
    let mut distance_from: HashMap<char, Vec<char>> = HashMap::new();
    distance_from.insert('r', vec!['r', 'v', 'b', 'g', 'y', 'o']);
    distance_from.insert('o', vec!['o', 'r', 'v', 'b', 'g', 'y']);
    distance_from.insert('y', vec!['y', 'o', 'r', 'v', 'b', 'g']);
    distance_from.insert('g', vec!['g', 'y', 'o', 'r', 'v', 'b']);
    distance_from.insert('b', vec!['b', 'g', 'y', 'o', 'r', 'v']);
    distance_from.insert('v', vec!['v', 'b', 'g', 'y', 'o', 'r']);

    // While the original commands vector is not empty, find the next furthest character from the current character
    // Add it to the new_commands vector and remove it from the available commands list
    while !commands.is_empty() {
        let next_char = find_furthest_char(current_char, &distance_from, &commands);
        new_commands.push(next_char);
        current_char = next_char;
        // Remove the chosen character from the remaining commands
        if let Some(pos) = commands.iter().position(|&c| c == next_char) {
            commands.remove(pos);
        }
    }

    // Return the answer from part_one to get the total length of the new command sequence
    part_one(&new_commands.iter().collect::<String>())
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
        let example = advent_of_code::template::read_file_part("examples", DAY, 2);
        let examples: Vec<&str> = example.lines().collect();

        assert_eq!(part_two(examples[0]), Some(33));
        assert_eq!(part_two(examples[1]), Some(55));
        assert_eq!(part_two(examples[2]), Some(103));
    }
}
