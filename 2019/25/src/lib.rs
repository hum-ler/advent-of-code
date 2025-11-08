use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use std::{
        sync::mpsc::{Receiver, RecvError, Sender},
        thread::{self, JoinHandle},
    };

    use anyhow::{Context, Result, anyhow, bail};
    use itertools::Itertools;

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<String> {
        // Run the program interactively to scope out the layout and gather all the items that can
        // be picked up without ill effect.

        let commands = vec![
            "west",
            "take hypercube",
            "west",
            "take space law space brochure",
            "west",
            "north",
            "take shell",
            "west",
            "take mug",
            "south",
            "take festive hat",
            "north",
            "east",
            "south",
            "east",
            "east",
            "east",
            "south",
            "east",
            "take boulder",
            "west",
            "north",
            "east",
            "north",
            "west",
            "north",
            "take whirled peas",
            "west",
            "west",
            "take astronaut ice cream",
            "south",
            "drop hypercube",
            "drop space law space brochure",
            "drop shell",
            "drop mug",
            "drop festive hat",
            "drop boulder",
            "drop whirled peas",
            "drop astronaut ice cream",
        ];
        let pressure_sensitive_floor_direction = "south";

        let items = commands
            .iter()
            .filter(|&s| s.starts_with("take "))
            .map(|s| s.strip_prefix("take "))
            .collect::<Option<Vec<_>>>()
            .context("Cannot derive items")?;

        let computer = Computer::try_new(input)?;

        computer.recv_output()?;
        computer.run_commands(&commands)?;

        for combination in items.into_iter().powerset() {
            if let CombinationWeight::Correct(output) =
                test_combination(combination, pressure_sensitive_floor_direction, &computer)?
            {
                if let Some((_, token)) = output
                    .trim_end()
                    .strip_suffix(r#" on the keypad at the main airlock.""#)
                    .and_then(|s| s.rsplit_once(" "))
                {
                    return Ok(String::from(token));
                } else {
                    bail!("Cannot extract code from input: {}", output);
                }
            }
        }

        Err(anyhow!("Cannot find code"))
    }

    struct Computer {
        input_stream: Option<Sender<isize>>,
        output_stream: Option<Receiver<isize>>,
        join_handle: Option<JoinHandle<Result<()>>>,
    }

    impl Drop for Computer {
        fn drop(&mut self) {
            drop(self.input_stream.take());

            if let Some(join_handle) = self.join_handle.take() {
                match join_handle.join() {
                    Ok(Ok(_)) => {}
                    Ok(Err(error)) => {
                        if !error.is::<RecvError>() {
                            eprintln!("{:?}", error);
                        }
                    }
                    Err(error) => eprintln!("{:?}", error),
                }
            }
        }
    }

    impl Computer {
        fn try_new(program: &str) -> Result<Self> {
            let (mut intcode, input_stream, output_stream) = Intcode::new(program)?;
            let join_handle = thread::spawn(move || intcode.run());

            Ok(Self {
                input_stream: Some(input_stream),
                output_stream: Some(output_stream),
                join_handle: Some(join_handle),
            })
        }

        /// Receives output from the intcode program.
        fn recv_output(&self) -> Result<String> {
            let Some(output_stream) = &self.output_stream else {
                bail!("Cannot extract output stream");
            };

            let mut output = String::new();
            loop {
                match output_stream.recv() {
                    Ok(d) => {
                        if !(0..255).contains(&d) {
                            bail!("Invalid ASCII value: {}", d);
                        }

                        let ch = d as u8 as char;
                        output.push(ch);

                        if output.ends_with("Command?") {
                            break;
                        }
                    }
                    Err(_) => {
                        if !output.is_empty() {
                            return Ok(output);
                        } else {
                            bail!("Stream disconnected.");
                        }
                    }
                }
            }

            Ok(output)
        }

        /// Sends input to the intcode program.
        ///
        /// Input should *not* include the final newline.
        fn send_input(&self, input: &str) -> Result<()> {
            let Some(input_stream) = &self.input_stream else {
                bail!("Cannot extract input stream");
            };

            for ch in input.chars() {
                input_stream.send(ch as u8 as isize)?;
            }
            input_stream.send(10)?;

            Ok(())
        }

        fn run_commands(&self, commands: &[&str]) -> Result<String> {
            commands
                .iter()
                .map(|command| {
                    self.send_input(command)?;
                    self.recv_output()
                })
                .collect()
        }
    }

    /// The result from a weight test of a combination of items.
    enum CombinationWeight {
        /// Combination is lighter than expected weight.
        Under,

        /// Combination is heavier than expected weight.
        Over,

        /// Combination is at the correct weight.
        ///
        /// Embeds the intcode output.
        Correct(String),
    }

    fn test_combination(
        combination: Vec<&str>,
        pressure_sensitive_floor_direction: &str,
        computer: &Computer,
    ) -> Result<CombinationWeight> {
        let (take_commands, drop_commands): (Vec<_>, Vec<_>) = combination
            .into_iter()
            .map(|item| (format!("take {}", item), format!("drop {}", item)))
            .unzip();
        let take_commands = take_commands.iter().map(String::as_str).collect::<Vec<_>>();
        let drop_commands = drop_commands.iter().map(String::as_str).collect::<Vec<_>>();

        computer.run_commands(&take_commands)?;

        let floor_response = computer.run_commands(&[pressure_sensitive_floor_direction])?;
        let weight_comparison = if floor_response.contains("heavier") {
            CombinationWeight::Over
        } else if floor_response.contains("lighter") {
            CombinationWeight::Under
        } else if floor_response.contains("proceed") {
            return Ok(CombinationWeight::Correct(floor_response));
        } else {
            bail!("Unexpected response: {}", floor_response);
        };

        computer.run_commands(&drop_commands)?;

        Ok(weight_comparison)
    }
}
