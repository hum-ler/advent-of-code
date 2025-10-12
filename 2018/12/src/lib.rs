use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashSet, str::FromStr};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let (mut plants, rules) = parse_input_into_plants_and_rules(input)?;

        for _ in 0..20 {
            plants.generation(&rules)?;
        }

        Ok(plants
            .pots
            .into_iter()
            .enumerate()
            .fold(0, |acc, (index, pot)| {
                if pot {
                    acc + plants.zero_ptr + index as isize
                } else {
                    acc
                }
            }))
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        // By inspecting the generations, we find that pots will eventually settle into a constant
        // pattern, with zero_ptr increasing by 1 per iteration.

        let (mut plants, rules) = parse_input_into_plants_and_rules(input)?;

        let mut history = HashSet::new();
        history.insert(plants.pots.clone());

        let mut iteration = 0;
        loop {
            plants.generation(&rules)?;
            iteration += 1;

            if history.contains(&plants.pots) {
                break;
            } else {
                history.insert(plants.pots.clone());
            }
        }

        let remaining_iterations = 50000000000 - iteration;
        let final_zero_ptr = plants.zero_ptr + remaining_iterations;

        Ok(plants
            .pots
            .into_iter()
            .enumerate()
            .fold(0, |acc, (index, pot)| {
                if pot {
                    acc + final_zero_ptr + index as isize
                } else {
                    acc
                }
            }))
    }

    type Rules = HashSet<[bool; 5]>;

    fn parse_input_into_plants_and_rules(input: &str) -> Result<(Plants, Rules)> {
        let Some((plants, rules)) = input
            .strip_prefix("initial state: ")
            .and_then(|s| s.split_once("\n\n"))
        else {
            return Err(anyhow!(
                "Cannot split input into plants and rules: {}",
                input
            ));
        };

        let plants = plants.parse()?;

        let rules = rules
            .lines()
            .map(|line| {
                let Some((pattern, result)) = line.split_once(" => ") else {
                    return Err(anyhow!(
                        "Cannot split input into pattern and result: {}",
                        line
                    ));
                };

                if result == "#" {
                    let pattern = pattern
                        .chars()
                        .map(|ch| match ch {
                            '#' => Ok(true),
                            '.' => Ok(false),
                            _ => Err(anyhow!("Invalid pot: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()?;

                    if pattern.len() != 5 {
                        return Err(anyhow!(
                            "Invalid pattern len ({}): {:?}",
                            pattern.len(),
                            pattern
                        ));
                    }
                    let pattern: [bool; 5] = pattern
                        .try_into()
                        .map_err(|_| anyhow!("Cannot convert pattern to array"))?;

                    Ok(Some(pattern))
                } else {
                    Ok(None)
                }
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect::<Rules>();

        Ok((plants, rules))
    }

    #[derive(Clone, Eq, Hash, PartialEq)]
    struct Plants {
        pots: Vec<bool>,

        // The virtual index of the 0th-element in pots.
        zero_ptr: isize,
    }

    impl FromStr for Plants {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let pots = s
                .chars()
                .map(|ch| match ch {
                    '#' => Ok(true),
                    '.' => Ok(false),
                    _ => Err(anyhow!("Invalid pot: {}", ch)),
                })
                .collect::<Result<Vec<_>>>()?;

            Ok(Self { pots, zero_ptr: 0 })
        }
    }

    impl Plants {
        fn generation(&mut self, rules: &Rules) -> Result<()> {
            // Pad with empty pots.
            let mut pots = vec![false; 4];
            pots.extend(&self.pots);
            pots.extend([false; 4]);

            // Apply rules.
            pots = pots
                .windows(5)
                .map(|window| rules.contains(window))
                .collect();

            // Trim empty pots.
            if pots.iter().all(|pot| !*pot) {
                return Err(anyhow!("pots is empty"));
            }
            let Some(tail_pos) = pots.iter().rposition(|pot| *pot) else {
                return Err(anyhow!("Cannot find tail pos"));
            };
            pots.truncate(tail_pos + 1);
            let Some(head_pos) = pots.iter().position(|pot| *pot) else {
                return Err(anyhow!("Cannot find head pos"));
            };
            let pots = pots.split_off(head_pos);

            // Update zero_ptr.
            //
            // A padding of 4 adds 2 positions (at the front) when reduced.
            self.pots = pots;
            self.zero_ptr = self.zero_ptr - 2 + head_pos as isize;

            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"initial state: #..#.#..##......###...###

...## => #
..#.. => #
.#... => #
.#.#. => #
.#.## => #
.##.. => #
.#### => #
#.#.# => #
#.### => #
##.#. => #
##.## => #
###.. => #
###.# => #
####. => #";

            assert_eq!(part_1(input).unwrap(), 325);
        }
    }
}
