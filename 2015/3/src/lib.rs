use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let directions = parse_input_into_directions(input)?;

        Ok(houses_visited(&directions).len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let directions = parse_input_into_directions(input)?;

        let visited_by_santa = houses_visited(directions.iter().step_by(2));
        let visited_by_robo_santa = houses_visited(directions.iter().skip(1).step_by(2));

        Ok(visited_by_santa.union(&visited_by_robo_santa).count())
    }

    fn parse_input_into_directions(input: &str) -> Result<Vec<char>> {
        input
            .chars()
            .map(|ch| {
                if matches!(ch, '^' | '>' | 'v' | '<') {
                    Ok(ch)
                } else {
                    Err(anyhow!("Invalid input: {}", ch))
                }
            })
            .collect()
    }

    /// Collects the coords of houses that were visited, based on the given directions.
    ///
    /// The starting location is (0, 0) and always included in the set.
    fn houses_visited<'a>(directions: impl IntoIterator<Item = &'a char>) -> HashSet<(i32, i32)> {
        let mut houses_visited = directions
            .into_iter()
            .scan((0, 0), |state, ch| {
                match ch {
                    '^' => *state = (state.0 - 1, state.1),
                    '>' => *state = (state.0, state.1 + 1),
                    'v' => *state = (state.0 + 1, state.1),
                    '<' => *state = (state.0, state.1 - 1),
                    _ => unreachable!(),
                }

                Some(*state)
            })
            .collect::<HashSet<_>>();
        houses_visited.insert((0, 0));

        houses_visited
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1(">").unwrap(), 2);
            assert_eq!(part_1("^>v<").unwrap(), 4);
            assert_eq!(part_1("^v^v^v^v^v").unwrap(), 2);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("^v").unwrap(), 3);
            assert_eq!(part_2("^>v<").unwrap(), 3);
            assert_eq!(part_2("^v^v^v^v^v").unwrap(), 11);
        }
    }
}
