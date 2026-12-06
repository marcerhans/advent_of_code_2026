const INPUT: &str = include_str!("input");
const PATTERN: &str = "roygbv";

pub fn run() {
    part1::run();
    part2::run();
}

mod part1 {
    use super::*;

    pub fn run() {
        let mut total_steps = 0;
        for c in INPUT.chars() {
            total_steps += steps_to_next_waypoint(&PATTERN, total_steps, c)
        }
        println!("[part1] Total steps: {total_steps}!");
    }

    pub fn steps_to_next_waypoint(pattern: &str, total_steps: usize, next_waypoint: char) -> usize {
        let mut steps_to_waypoint = 0;
        let pattern_chars = pattern.chars().collect::<Vec<char>>();
        loop {
            let index = (total_steps + 1 + steps_to_waypoint) % pattern.len();
            steps_to_waypoint += 1;
            if next_waypoint == pattern_chars[index] {
                break;
            }
        }
        steps_to_waypoint
    }
}

mod part2 {
    use super::*;

    pub fn run() {
        let input = rearrange_input(&INPUT, &PATTERN);
        let mut total_steps = 0;
        for c in input.chars() {
            total_steps += part1::steps_to_next_waypoint(&PATTERN, total_steps, c)
        }
        println!("[part2] Total steps: {total_steps}!");
    }

    fn rearrange_input(input: &str, pattern: &str) -> String {
        let mut rearranged_input = input.chars().collect::<Vec<char>>();
        rearranged_input.sort_by(|ac, bc| {
            let a_weight = distance_to_root(*ac, pattern);
            let b_weight = distance_to_root(*bc, pattern);
            Ord::cmp(&b_weight, &a_weight)
        });
        rearranged_input.iter().collect()
    }

    fn distance_to_root(root: char, pattern: &str) -> usize {
        let len = pattern.len();
        let chars  = pattern.chars().collect::<Vec<char>>();
        let mut distance = len;
        while root != chars[distance % len] {
            distance -= 1;
        }
        distance
    }
}