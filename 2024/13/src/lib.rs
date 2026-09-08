use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};
    use nalgebra::{Point2, Vector2, matrix, point, vector};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let claw_machines = input
            .split_terminator("\n\n")
            .map(str::parse::<ClawMachine>)
            .collect::<Result<Vec<_>>>()?;

        Ok(claw_machines
            .iter()
            .map(ClawMachine::min_button_presses)
            .fold(0, |acc, button_presses| match button_presses {
                Some((a, b)) => acc + a * 3 + b,
                None => acc,
            }))
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let claw_machines = input
            .split_terminator("\n\n")
            .map(str::parse::<ClawMachine>)
            .collect::<Result<Vec<_>>>()?;

        Ok(claw_machines
            .into_iter()
            .map(ClawMachine::increase_prize_position)
            .map(|claw_machine| claw_machine.min_button_presses())
            .fold(0, |acc, button_presses| match button_presses {
                Some((a, b)) => acc + a * 3 + b,
                None => acc,
            }))
    }

    struct ClawMachine {
        a: Vector2<u64>,
        b: Vector2<u64>,
        prize: Point2<u64>,
    }

    impl std::str::FromStr for ClawMachine {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let lines = s.lines().collect::<Vec<_>>();
            if lines.len() != 3 {
                bail!("Invalid input: {}", s);
            }

            let Some((x, y)) = lines[0]
                .strip_prefix("Button A: X+")
                .and_then(|s| s.split_once(", Y+"))
            else {
                bail!("Cannot split input into x and y: {}", lines[0]);
            };
            let x = x.parse()?;
            let y = y.parse()?;
            let a = vector![x, y];

            let Some((x, y)) = lines[1]
                .strip_prefix("Button B: X+")
                .and_then(|s| s.split_once(", Y+"))
            else {
                bail!("Cannot split input into x and y: {}", lines[1]);
            };
            let x = x.parse()?;
            let y = y.parse()?;
            let b = vector![x, y];

            let Some((x, y)) = lines[2]
                .strip_prefix("Prize: X=")
                .and_then(|s| s.split_once(", Y="))
            else {
                bail!("Cannot split input into x and y: {}", lines[2]);
            };
            let x = x.parse()?;
            let y = y.parse()?;
            let prize = point![x, y];

            Ok(Self { a, b, prize })
        }
    }

    impl ClawMachine {
        fn min_button_presses(&self) -> Option<(u64, u64)> {
            // p_a * a.x + p_b * b.x = prize.x
            // p_a * a.y + p_b * b.y = prize.y

            let coefficients = matrix![
                self.a.x as f64, self.b.x as f64;
                self.a.y as f64, self.b.y as f64
            ];
            let constants = matrix![self.prize.x as f64; self.prize.y as f64];

            let solution = coefficients.lu().solve(&constants)?;
            let button_a_presses = solution.x.round() as u64; // cast eliminates negatives
            let button_b_presses = solution.y.round() as u64; // cast eliminates negatives

            (button_a_presses * self.a.x + button_b_presses * self.b.x == self.prize.x
                && button_a_presses * self.a.y + button_b_presses * self.b.y == self.prize.y)
                .then_some((button_a_presses, button_b_presses))
        }

        fn increase_prize_position(mut self) -> Self {
            self.prize.x += 10000000000000;
            self.prize.y += 10000000000000;

            self
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "Button A: X+94, Y+34
Button B: X+22, Y+67
Prize: X=8400, Y=5400

Button A: X+26, Y+66
Button B: X+67, Y+21
Prize: X=12748, Y=12176

Button A: X+17, Y+86
Button B: X+84, Y+37
Prize: X=7870, Y=6450

Button A: X+69, Y+23
Button B: X+27, Y+71
Prize: X=18641, Y=10279";

            assert_eq!(part_1(input).unwrap(), 480);
        }
    }
}
