use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        Ok(input.lines().filter(|line| is_old_nice(line)).count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        Ok(input.lines().filter(|line| is_new_nice(line)).count())
    }

    /// Checks if a string is "nice" using part 1 rules.
    fn is_old_nice(input: &str) -> bool {
        let chars = input.chars().collect::<Vec<_>>();

        // Need at least 3 vowels.
        if chars.len() < 3 {
            return false;
        }

        let mut vowels = 0;
        let mut doubles = 0;

        // Handle first char. Later, we will only check the second char in each window.
        if matches!(chars[0], 'a' | 'e' | 'i' | 'o' | 'u') {
            vowels += 1;
        }

        for window in chars.windows(2) {
            if matches!(window[1], 'a' | 'e' | 'i' | 'o' | 'u') {
                vowels += 1;
            }

            if window[0] == window[1] {
                doubles += 1;
            }

            if matches!(window, ['a', 'b'] | ['c', 'd'] | ['p', 'q'] | ['x', 'y']) {
                return false;
            }
        }

        vowels >= 3 && doubles >= 1
    }

    /// Checks if a string is "nice" using part 2 rules.
    fn is_new_nice(input: &str) -> bool {
        let chars = input.chars().collect::<Vec<_>>();

        // Need at least "xyxy".
        if chars.len() < 4 {
            return false;
        }

        // xy_pair -> pos
        let mut xy = HashMap::new();

        let mut xy_matches = 0;
        let mut xyx_repeats = 0;

        // Populate with first pair. Later, we will only check the second pair in each window.
        xy.entry(&chars[0..2]).or_default();

        for (index, window) in chars.windows(3).enumerate() {
            let pos = index + 1;

            if xy.contains_key(&window[1..]) {
                if pos - xy[&window[1..]] > 1 {
                    xy_matches += 1;
                }
            } else {
                xy.entry(&window[1..]).or_insert(pos);
            }

            if window[0] == window[2] {
                xyx_repeats += 1;
            }

            if xy_matches > 0 && xyx_repeats > 0 {
                return true;
            }
        }

        false
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("ugknbfddgicrmopn").unwrap(), 1);
            assert_eq!(part_1("aaa").unwrap(), 1);
            assert_eq!(part_1("jchzalrnumimnmhp").unwrap(), 0);
            assert_eq!(part_1("haegwjzuvuyypxyu").unwrap(), 0);
            assert_eq!(part_1("dvszwmarrgswjxmb").unwrap(), 0);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("qjhvhtzxzqqjkmpb").unwrap(), 1);
            assert_eq!(part_2("xxyxx").unwrap(), 1);
            assert_eq!(part_2("uurcxstgmygtbstg").unwrap(), 0);
            assert_eq!(part_2("ieodomkazucvgmuy").unwrap(), 0);
        }

        #[test]
        fn test_2() {
            assert_eq!(part_2("xxxx").unwrap(), 1);
        }
    }
}
