use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        TuringMachine::try_from(input)?.run()
    }

    struct State<'a> {
        id: &'a str,
        value_if_zero: bool,
        offset_if_zero: i32,
        state_if_zero: &'a str,
        value_if_one: bool,
        offset_if_one: i32,
        state_if_one: &'a str,
    }

    impl<'a> TryFrom<&'a str> for State<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let lines = value.lines().collect::<Vec<_>>();
            if lines.len() != 9 {
                return Err(anyhow!("Invalid state: {}", value));
            }

            let Some(id) = lines[0]
                .strip_prefix("In state ")
                .and_then(|s| s.strip_suffix(':'))
            else {
                return Err(anyhow!("Cannot extract ID from input: {}", lines[0]));
            };

            if !lines[2].starts_with("    - Write the value ") {
                return Err(anyhow!(
                    "Cannot extract value if 0 from input: {}",
                    lines[2]
                ));
            }
            let value_if_zero = lines[2].ends_with("1.");

            if !lines[3].starts_with("    - Move one slot to the ") {
                return Err(anyhow!(
                    "Cannot extract offset if 0 from input: {}",
                    lines[3]
                ));
            }
            let offset_if_zero = if lines[3].ends_with("left.") { -1 } else { 1 };

            let Some(state_if_zero) = lines[4]
                .strip_prefix("    - Continue with state ")
                .and_then(|s| s.strip_suffix('.'))
            else {
                return Err(anyhow!(
                    "Cannot extract state if 0 from input: {}",
                    lines[4]
                ));
            };

            if !lines[6].starts_with("    - Write the value ") {
                return Err(anyhow!(
                    "Cannot extract value if 1 from input: {}",
                    lines[6]
                ));
            }
            let value_if_one = lines[6].ends_with("1.");

            if !lines[7].starts_with("    - Move one slot to the ") {
                return Err(anyhow!(
                    "Cannot extract offset if 1 from input: {}",
                    lines[7]
                ));
            }
            let offset_if_one = if lines[7].ends_with("left.") { -1 } else { 1 };

            let Some(state_if_one) = lines[8]
                .strip_prefix("    - Continue with state ")
                .and_then(|s| s.strip_suffix('.'))
            else {
                return Err(anyhow!(
                    "Cannot extract state if 1 from input: {}",
                    lines[8]
                ));
            };

            Ok(Self {
                id,
                value_if_zero,
                offset_if_zero,
                state_if_zero,
                value_if_one,
                offset_if_one,
                state_if_one,
            })
        }
    }

    /// Represents a "Turing Machine".
    struct TuringMachine<'a> {
        /// The indices of one values on the tape.
        tape_ones: HashSet<i32>,

        states: HashMap<&'a str, State<'a>>,
        tape_index: i32,
        state: &'a str,
        diagnostic_checksum: usize,
    }

    impl<'a> TryFrom<&'a str> for TuringMachine<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((header, states)) = value.split_once("\n\n") else {
                return Err(anyhow!(
                    "Cannot split input into header and states: {}",
                    value
                ));
            };

            let lines = header.lines().collect::<Vec<_>>();
            if lines.len() != 2 {
                return Err(anyhow!("Invalid header: {}", header));
            }

            let Some(state) = lines[0]
                .strip_prefix("Begin in state ")
                .and_then(|s| s.strip_suffix('.'))
            else {
                return Err(anyhow!("Cannot extract state from input: {}", lines[0]));
            };
            let Some(diagnostic_checksum) = lines[1]
                .strip_prefix("Perform a diagnostic checksum after ")
                .and_then(|s| s.strip_suffix(" steps."))
            else {
                return Err(anyhow!(
                    "Cannot extract diagnostic checksum from input: {}",
                    lines[1]
                ));
            };
            let diagnostic_checksum = diagnostic_checksum.parse()?;

            let states = states
                .split_terminator("\n\n")
                .map(State::try_from)
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .map(|state| (state.id, state))
                .collect();

            Ok(Self {
                tape_ones: Default::default(),
                states,
                tape_index: Default::default(),
                state,
                diagnostic_checksum,
            })
        }
    }

    impl TuringMachine<'_> {
        /// Runs the program until [TuringMachine::diagnostic_checksum] is produced.
        fn run(&mut self) -> Result<usize> {
            for _ in 0..self.diagnostic_checksum {
                self.step()?;
            }

            Ok(self.tape_ones.len())
        }

        /// Runs the logic of the current [State] (pointed to by [TuringMachine::state]).
        ///
        /// Updates [TuringMachine::tape_ones], [TuringMachine::tape_index], and
        /// [TuringMachine::state] where necessary.
        fn step(&mut self) -> Result<()> {
            let Some(state) = self.states.get(self.state) else {
                return Err(anyhow!("Cannot retrieve state: {}", self.state));
            };

            if self.tape_ones.contains(&self.tape_index) {
                if !state.value_if_one {
                    self.tape_ones.remove(&self.tape_index);
                }
                self.tape_index += state.offset_if_one;
                self.state = state.state_if_one;
            } else {
                if state.value_if_zero {
                    self.tape_ones.insert(self.tape_index);
                }
                self.tape_index += state.offset_if_zero;
                self.state = state.state_if_zero;
            }

            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Begin in state A.
Perform a diagnostic checksum after 6 steps.

In state A:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state B.
  If the current value is 1:
    - Write the value 0.
    - Move one slot to the left.
    - Continue with state B.

In state B:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the left.
    - Continue with state A.
  If the current value is 1:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state A.";

            assert_eq!(part_1(input).unwrap(), 3);
        }
    }
}
