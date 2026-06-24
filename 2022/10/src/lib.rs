use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let instructions = input
            .lines()
            .map(str::parse::<Instruction>)
            .collect::<Result<Vec<_>>>()?;

        let register_value = convert_instructions_to_register_value(&instructions);
        if register_value.len() < 220 {
            bail!("Instructions do not last 220 cycles");
        }

        Ok(register_value
            .into_iter()
            .enumerate()
            .skip(19)
            .step_by(40)
            .take(6) // 19, 59, 99, 139, 179, 219
            .map(|(cycle, value)| (cycle + 1) as i32 * value)
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let instructions = input
            .lines()
            .map(str::parse::<Instruction>)
            .collect::<Result<Vec<_>>>()?;

        let register_value = convert_instructions_to_register_value(&instructions);
        if register_value.len() < 240 {
            bail!("Instructions do not last 240 cycles");
        }

        Ok(draw_crt(&register_value[..240]))
    }

    enum Instruction {
        Noop,
        AddX(i32),
    }

    impl FromStr for Instruction {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "noop" => Ok(Self::Noop),
                s if s.starts_with("addx ") => {
                    let Some(value) = s.strip_prefix("addx ") else {
                        bail!("Cannot extract value from input: {}", s);
                    };

                    let value = value.parse()?;

                    Ok(Self::AddX(value))
                }
                _ => Err(anyhow!("Invalid instruction: {}", s)),
            }
        }
    }

    /// Calculates the register value *during* each cycle.
    fn convert_instructions_to_register_value(instructions: &[Instruction]) -> Vec<i32> {
        instructions
            .iter()
            .scan(1, |state, instruction| match instruction {
                Instruction::Noop => Some(vec![*state]),
                Instruction::AddX(value) => {
                    let output = *state;

                    *state += value;

                    Some(vec![output, output])
                }
            })
            .flatten()
            .collect()
    }

    /// Draws the lit ('#') / unlit ('.') pixels on the CRT screen.
    ///
    /// For the entire screen to be drawn, there must be at least 240 cycles.
    fn draw_crt(register_value: &[i32]) -> String {
        register_value
            .iter()
            .enumerate()
            .take(240)
            .flat_map(|(cycle, centre_pixel)| {
                let mut output =
                    if (centre_pixel - 1..=centre_pixel + 1).contains(&(cycle as i32 % 40)) {
                        vec!['#']
                    } else {
                        vec!['.']
                    };

                // Throw in a newline at the appropriate cycles.
                if [39, 79, 119, 159, 199].contains(&cycle) {
                    output.push('\n');
                }

                output
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"addx 15
addx -11
addx 6
addx -3
addx 5
addx -1
addx -8
addx 13
addx 4
noop
addx -1
addx 5
addx -1
addx 5
addx -1
addx 5
addx -1
addx 5
addx -1
addx -35
addx 1
addx 24
addx -19
addx 1
addx 16
addx -11
noop
noop
addx 21
addx -15
noop
noop
addx -3
addx 9
addx 1
addx -3
addx 8
addx 1
addx 5
noop
noop
noop
noop
noop
addx -36
noop
addx 1
addx 7
noop
noop
noop
addx 2
addx 6
noop
noop
noop
noop
noop
addx 1
noop
noop
addx 7
addx 1
noop
addx -13
addx 13
addx 7
noop
addx 1
addx -33
noop
noop
noop
addx 2
noop
noop
noop
addx 8
noop
addx -1
addx 2
addx 1
noop
addx 17
addx -9
addx 1
addx 1
addx -3
addx 11
noop
noop
addx 1
noop
addx 1
noop
noop
addx -13
addx -19
addx 1
addx 3
addx 26
addx -30
addx 12
addx -1
addx 3
addx 1
noop
noop
noop
addx -9
addx 18
addx 1
addx 2
noop
noop
addx 9
noop
noop
noop
addx -1
addx 2
addx -37
addx 1
addx 3
noop
addx 15
addx -21
addx 22
addx -6
addx 1
noop
addx 2
addx 1
noop
addx -10
noop
noop
addx 20
addx 1
addx 2
addx 2
addx -6
addx -11
noop
noop
noop";

        #[test]
        fn example_1_a() {
            let instructions = [
                Instruction::Noop,
                Instruction::AddX(3),
                Instruction::AddX(-5),
            ];

            // Note that the value -1 for (uninvolved) 6th cycle is not included.
            assert_eq!(
                convert_instructions_to_register_value(&instructions),
                [1, 1, 1, 4, 4]
            );
        }

        #[test]
        fn example_1_b() {
            assert_eq!(part_1(INPUT).unwrap(), 13140);
        }

        #[test]
        fn example_2() {
            assert_eq!(
                part_2(INPUT).unwrap(),
                r"##..##..##..##..##..##..##..##..##..##..
###...###...###...###...###...###...###.
####....####....####....####....####....
#####.....#####.....#####.....#####.....
######......######......######......####
#######.......#######.......#######....."
            );
        }
    }
}
