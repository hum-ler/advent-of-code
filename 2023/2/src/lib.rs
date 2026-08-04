use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::max, str::FromStr};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let games = input
            .lines()
            .map(str::parse::<Game>)
            .collect::<Result<Vec<_>>>()?;

        Ok(games
            .into_iter()
            .filter(Game::is_possible)
            .map(|game| game.id)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let games = input
            .lines()
            .map(str::parse::<Game>)
            .collect::<Result<Vec<_>>>()?;

        Ok(games
            .iter()
            .map(Game::min_cubes)
            .map(|handful| handful.power())
            .sum())
    }

    /// (red, green, blue)
    #[derive(Default)]
    struct Handful(u32, u32, u32);

    impl std::ops::Add for Handful {
        type Output = Self;

        fn add(self, rhs: Self) -> Self::Output {
            Self(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
        }
    }

    impl FromStr for Handful {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            s.split_terminator(", ")
                .map(|token| {
                    let Some((quantity, colour)) = token.split_once(' ') else {
                        bail!("Cannot split input into quantity and colour: {}", token);
                    };

                    let quantity = quantity.parse()?;

                    match colour {
                        "red" => Ok(Self(quantity, 0, 0)),
                        "green" => Ok(Self(0, quantity, 0)),
                        "blue" => Ok(Self(0, 0, quantity)),
                        _ => Err(anyhow!("Invalid colour: {}", colour)),
                    }
                })
                .sum()
        }
    }

    impl std::iter::Sum for Handful {
        fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
            iter.fold(Default::default(), |acc, handful| acc + handful)
        }
    }

    impl Handful {
        fn power(&self) -> u32 {
            self.0 * self.1 * self.2
        }
    }

    struct Game {
        id: u32,
        handfuls: Vec<Handful>,
    }

    impl FromStr for Game {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((id, handfuls)) = s.strip_prefix("Game ").and_then(|s| s.split_once(": "))
            else {
                bail!("Cannot split input into id and handfuls: {}", s);
            };

            let id = id.parse()?;

            let handfuls = handfuls
                .split_terminator("; ")
                .map(str::parse)
                .collect::<Result<Vec<_>>>()?;

            Ok(Self { id, handfuls })
        }
    }

    impl Game {
        const RED_CUBES: u32 = 12;
        const GREEN_CUBES: u32 = 13;
        const BLUE_CUBES: u32 = 14;

        fn is_possible(&self) -> bool {
            self.handfuls.iter().all(|handful| {
                handful.0 <= Self::RED_CUBES
                    && handful.1 <= Self::GREEN_CUBES
                    && handful.2 <= Self::BLUE_CUBES
            })
        }

        fn min_cubes(&self) -> Handful {
            self.handfuls
                .iter()
                .fold(Default::default(), |acc, handful| {
                    Handful(
                        max(acc.0, handful.0),
                        max(acc.1, handful.1),
                        max(acc.2, handful.2),
                    )
                })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 8);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 2286);
        }
    }
}
