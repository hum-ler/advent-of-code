use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, str::FromStr};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let mut area = input.parse::<Area>()?;

        for _ in 0..10 {
            area.evolve();
        }

        let (trees, lumberyards) =
            area.grid
                .into_iter()
                .flatten()
                .fold((0, 0), |acc, acre| match acre {
                    Acre::OpenGround => acc,
                    Acre::Trees => (acc.0 + 1, acc.1),
                    Acre::Lumberyard => (acc.0, acc.1 + 1),
                });

        Ok(trees * lumberyards)
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut area = input.parse::<Area>()?;

        let mut iteration = 0;
        let mut history = HashMap::new();
        history.entry(area.grid.clone()).or_default();
        loop {
            area.evolve();
            iteration += 1;

            if history.contains_key(&area.grid) {
                break;
            } else {
                history.entry(area.grid.clone()).or_insert(iteration);
            }
        }

        let cycle = iteration - history[&area.grid];
        let remaining_iterations = (1000000000 - iteration) % cycle;
        for _ in 0..remaining_iterations {
            area.evolve();
        }

        let (trees, lumberyards) =
            area.grid
                .into_iter()
                .flatten()
                .fold((0, 0), |acc, acre| match acre {
                    Acre::OpenGround => acc,
                    Acre::Trees => (acc.0 + 1, acc.1),
                    Acre::Lumberyard => (acc.0, acc.1 + 1),
                });

        Ok(trees * lumberyards)
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Acre {
        OpenGround,
        Trees,
        Lumberyard,
    }

    #[derive(Clone)]
    struct Area {
        grid: Vec<Vec<Acre>>,
        size: usize,
    }

    impl FromStr for Area {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let grid = s
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|ch| match ch {
                            '.' => Ok(Acre::OpenGround),
                            '|' => Ok(Acre::Trees),
                            '#' => Ok(Acre::Lumberyard),
                            _ => Err(anyhow!("Invalid acre: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;

            let size = grid.len();
            for row in &grid {
                if row.len() != size {
                    return Err(anyhow!("Invalid input (not a square): {}", s));
                }
            }

            Ok(Self { grid, size })
        }
    }

    impl Area {
        fn evolve(&mut self) {
            let snapshot = self.clone();

            self.grid = (0..self.size)
                .map(|row| {
                    (0..self.size)
                        .map(|col| {
                            match (
                                snapshot.grid[row][col],
                                snapshot.count_neighbour_types((row, col)),
                            ) {
                                (Acre::OpenGround, (_, 3.., _)) => Acre::Trees,
                                (Acre::Trees, (_, _, 3..)) => Acre::Lumberyard,
                                (Acre::Lumberyard, (_, 1.., 1..)) => Acre::Lumberyard,
                                (Acre::Lumberyard, _) => Acre::OpenGround,
                                _ => snapshot.grid[row][col],
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
        }

        fn count_neighbour_types(&self, pos: Pos) -> (usize, usize, usize) {
            let mut neighbours = Vec::new();

            let (row, col) = pos;
            if row > 0 {
                neighbours.push((row - 1, col));
            }
            if row > 0 && col < self.size - 1 {
                neighbours.push((row - 1, col + 1));
            }
            if col < self.size - 1 {
                neighbours.push((row, col + 1));
            }
            if row < self.size - 1 && col < self.size - 1 {
                neighbours.push((row + 1, col + 1));
            }
            if row < self.size - 1 {
                neighbours.push((row + 1, col));
            }
            if row < self.size - 1 && col > 0 {
                neighbours.push((row + 1, col - 1));
            }
            if col > 0 {
                neighbours.push((row, col - 1));
            }
            if row > 0 && col > 0 {
                neighbours.push((row - 1, col - 1));
            }

            neighbours.into_iter().fold(
                (0, 0, 0),
                |(open_ground, trees, lumberyards), (row, col)| match self.grid[row][col] {
                    Acre::OpenGround => (open_ground + 1, trees, lumberyards),
                    Acre::Trees => (open_ground, trees + 1, lumberyards),
                    Acre::Lumberyard => (open_ground, trees, lumberyards + 1),
                },
            )
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r".#.#...|#.
.....#|##|
.|..|...#.
..|#.....#
#.#|||#|#|
...#.||...
.|....|...
||...#|.#|
|.||||..|.
...#.|..|.";

            assert_eq!(part_1(input).unwrap(), 1147);
        }
    }
}
