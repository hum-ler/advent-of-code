use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::VecDeque;

    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        // Some observations about the tachyon manifold:
        //   (i) it alternates between rows with symbols ('S' or '^') and empty rows (all '.'s);
        //  (ii) the splitters are never placed right next to each other;
        // (iii) the splitters never in the left-most or right-most positions.

        let manifold = parse_input_into_tachyon_manifold(input)?;

        // Use bfs to count the num of splitters encountered by at least one beam.

        let Some(start) = manifold.iter().enumerate().find_map(|(row, elements)| {
            elements.iter().enumerate().find_map(|(col, element)| {
                matches!(element, ManifoldElement::Start).then_some((row, col))
            })
        }) else {
            bail!("Cannot find start pos");
        };

        let mut beams = VecDeque::from([start]);
        let mut splits = 0;

        while let Some(beam) = beams.pop_front() {
            let (row, col) = beam;

            if row == manifold.len() - 1 {
                continue;
            }

            // Remember to check whether the pos is already in the queue before pushing, otherwise
            // we may end up double-counting.
            match manifold[row + 1][col] {
                ManifoldElement::EmptySpace => {
                    if !beams.contains(&(row + 1, col)) {
                        beams.push_back((row + 1, col));
                    }
                }
                ManifoldElement::Splitter => {
                    if !beams.contains(&(row + 1, col - 1)) {
                        beams.push_back((row + 1, col - 1));
                    }
                    if !beams.contains(&(row + 1, col + 1)) {
                        beams.push_back((row + 1, col + 1));
                    }

                    splits += 1;
                }
                _ => {}
            }
        }

        Ok(splits)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let mut manifold = parse_input_into_tachyon_manifold(input)?;

        // Use flooding to record the num of timelines in which a particle passes through a pos.

        let Some(start) = manifold.iter().enumerate().find_map(|(row, elements)| {
            elements.iter().enumerate().find_map(|(col, element)| {
                matches!(element, ManifoldElement::Start).then_some((row, col))
            })
        }) else {
            bail!("Cannot find start pos");
        };

        let mut particles = VecDeque::from([start]);

        while let Some(particle) = particles.pop_front() {
            let (row, col) = particle;

            if row == manifold.len() - 1 {
                continue;
            }

            match (manifold[row][col], manifold[row + 1][col]) {
                // Start (fall into empty space).
                (ManifoldElement::Start, ManifoldElement::EmptySpace) => {
                    manifold[row + 1][col] = ManifoldElement::Particle(1);

                    particles.push_back((row + 1, col));
                }

                // Fall into empty space.
                (ManifoldElement::Particle(timelines), ManifoldElement::EmptySpace) => {
                    manifold[row + 1][col] = ManifoldElement::Particle(timelines);

                    particles.push_back((row + 1, col));
                }

                // Fall into existing particle pos.
                (
                    ManifoldElement::Particle(top_timelines),
                    ManifoldElement::Particle(bottom_timelines),
                ) => {
                    manifold[row + 1][col] =
                        ManifoldElement::Particle(top_timelines + bottom_timelines)
                }

                // Fall onto a splitter.
                (ManifoldElement::Particle(top_timelines), ManifoldElement::Splitter) => {
                    if let ManifoldElement::Particle(left_timelines) = manifold[row + 1][col - 1] {
                        // Lhs is an existing particle pos.
                        manifold[row + 1][col - 1] =
                            ManifoldElement::Particle(top_timelines + left_timelines);
                    } else {
                        // Lhs is an empty space.
                        manifold[row + 1][col - 1] = ManifoldElement::Particle(top_timelines);

                        particles.push_back((row + 1, col - 1));
                    };
                    if let ManifoldElement::Particle(right_timelines) = manifold[row + 1][col + 1] {
                        // Rhs is an existing particle pos.
                        manifold[row + 1][col + 1] =
                            ManifoldElement::Particle(top_timelines + right_timelines);
                    } else {
                        // Rhs is an empty space.
                        manifold[row + 1][col + 1] = ManifoldElement::Particle(top_timelines);

                        particles.push_back((row + 1, col + 1));
                    };
                }
                _ => {}
            }
        }

        manifold
            .last()
            .map(|row| {
                row.iter().fold(0, |acc, element| match element {
                    ManifoldElement::Particle(timelines) => acc + timelines,
                    _ => acc,
                })
            })
            .context("Cannot count timelines from bottom row")
    }

    #[derive(Clone, Copy)]
    enum ManifoldElement {
        Start,
        EmptySpace,
        Splitter,

        /// Pos where a particle passes through.
        ///
        /// Embeds the num of timelines in which a particle passes through this pos.
        Particle(u64),
    }

    fn parse_input_into_tachyon_manifold(input: &str) -> Result<Vec<Vec<ManifoldElement>>> {
        input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|ch| match ch {
                        'S' => Ok(ManifoldElement::Start),
                        '.' => Ok(ManifoldElement::EmptySpace),
                        '^' => Ok(ManifoldElement::Splitter),
                        _ => Err(anyhow!("Invalid manifold interior: {}", ch)),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 21);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 40);
        }
    }
}
