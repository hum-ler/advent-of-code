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

    pub(super) fn part_1(input: &str) -> Result<u8> {
        let bots = parse_input_into_bots(input)?;

        bots.into_iter()
            .find_map(|bot| {
                matches!((bot.value_low(), bot.value_high()), (Some(17), Some(61)))
                    .then_some(bot.id)
            })
            .ok_or(anyhow!("Cannot find bot that compares 17 and 61"))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let bots = parse_input_into_bots(input)?;

        let bin_0 = bin_value(0, &bots)?;
        let bin_1 = bin_value(1, &bots)?;
        let bin_2 = bin_value(2, &bots)?;

        Ok(bin_0 * bin_1 * bin_2)
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Connection {
        Bot(u8),
        Bin(u8),
    }

    impl FromStr for Connection {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((sub_type, id)) = s.split_once(" ") else {
                return Err(anyhow!("Cannot split input into type and id: {}", s));
            };

            let id = id.parse()?;

            match sub_type {
                "bot" => Ok(Self::Bot(id)),
                "output" => Ok(Self::Bin(id)),
                _ => Err(anyhow!("Invalid connection: {}", sub_type)),
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    struct Bot {
        id: u8,
        input_1: Option<u8>,
        input_2: Option<u8>,
        output_low: Connection,
        output_high: Connection,
    }

    impl FromStr for Bot {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((id, connections)) = s
                .strip_prefix("bot ")
                .and_then(|s| s.split_once(" gives low to "))
            else {
                return Err(anyhow!("Cannot split input into id and connections: {}", s));
            };

            let Some((output_low, output_high)) = connections.split_once(" and high to ") else {
                return Err(anyhow!(
                    "Cannot split input into low and high outputs: {}",
                    connections
                ));
            };

            let id = id.parse()?;
            let output_low = output_low.parse()?;
            let output_high = output_high.parse()?;

            Ok(Self {
                id,
                input_1: None,
                input_2: None,
                output_low,
                output_high,
            })
        }
    }

    impl Bot {
        /// Checks whether both [Bot::input_1] and [Bot::input_2] are set.
        fn has_inputs(&self) -> bool {
            self.input_1.is_some() && self.input_2.is_some()
        }

        /// Gets the lower value between [Bot::input_1] and [Bot::input_2].
        fn value_low(&self) -> Option<u8> {
            if self.has_inputs() {
                self.input_1.min(self.input_2)
            } else {
                None
            }
        }

        /// Gets the higher value between [Bot::input_1] and [Bot::input_2].
        fn value_high(&self) -> Option<u8> {
            if self.has_inputs() {
                self.input_1.max(self.input_2)
            } else {
                None
            }
        }

        /// Sets the given value to an available input slot.
        fn set_input(&mut self, value: u8) {
            // Already set?
            if let Some(input_1) = self.input_1
                && input_1 == value
            {
                return;
            }
            if let Some(input_2) = self.input_2
                && input_2 == value
            {
                return;
            }

            // Set to first None.
            if self.input_1.is_none() {
                self.input_1 = Some(value);

                return;
            }
            if self.input_2.is_none() {
                self.input_2 = Some(value);

                return;
            }

            unreachable!("Attempt to set value to {:?}: {}", self, value)
        }
    }

    /// Parses input into [Bot]s with all inputs resolved.
    fn parse_input_into_bots(input: &str) -> Result<Vec<Bot>> {
        // Pass 1: create bots.
        let mut bots = input
            .lines()
            .filter(|&line| !line.starts_with("value "))
            .map(str::parse)
            .collect::<Result<Vec<Bot>>>()?
            .into_iter()
            .map(|bot| (bot.id, bot))
            .collect::<HashMap<_, _>>();

        // Pass 2: set direct inputs.
        input
            .lines()
            .filter(|&line| line.starts_with("value "))
            .try_for_each(|line| {
                let Some((value, id)) = line
                    .strip_prefix("value ")
                    .and_then(|s| s.split_once(" goes to bot "))
                else {
                    return Err(anyhow!("Cannot split input into value and id: {}", line));
                };

                let id = id.parse()?;
                let value = value.parse()?;

                bots.entry(id).and_modify(|bot| bot.set_input(value));

                Ok(())
            })?;

        // Resolve indirect inputs.
        while !bots.values().all(Bot::has_inputs) {
            for bot in bots.clone().values() {
                if let Some(low_value) = bot.value_low() {
                    match bot.output_low {
                        Connection::Bot(id) => {
                            bots.entry(id).and_modify(|bot| bot.set_input(low_value));
                        }
                        Connection::Bin(_) => {}
                    }
                }
                if let Some(high_value) = bot.value_high() {
                    match bot.output_high {
                        Connection::Bot(id) => {
                            bots.entry(id).and_modify(|bot| bot.set_input(high_value));
                        }
                        Connection::Bin(_) => {}
                    }
                }
            }
        }

        Ok(bots.into_values().collect())
    }

    /// Finds the value for the bin with the given ID.
    fn bin_value(id: u8, bots: &[Bot]) -> Result<u32> {
        bots.iter()
            .find_map(|bot| {
                match (
                    bot.output_low,
                    bot.value_low(),
                    bot.output_high,
                    bot.value_high(),
                ) {
                    (Connection::Bin(x), Some(value), _, _)
                    | (_, _, Connection::Bin(x), Some(value))
                        if x == id =>
                    {
                        Some(value as u32)
                    }
                    _ => None,
                }
            })
            .ok_or(anyhow!("Cannot find value of bin: {}", id))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"value 5 goes to bot 2
bot 2 gives low to bot 1 and high to bot 0
value 3 goes to bot 1
bot 1 gives low to output 1 and high to bot 0
bot 0 gives low to output 2 and high to output 0
value 2 goes to bot 2";

            let bots = parse_input_into_bots(input).unwrap();
            assert_eq!(bots.len(), 3);

            let bot_2 = bots.iter().find(|bot| bot.id == 2).unwrap();
            assert_eq!(bot_2.value_low().unwrap(), 2);
            assert_eq!(bot_2.value_high().unwrap(), 5);

            let bot_0 = bots.iter().find(|bot| bot.id == 0).unwrap();
            assert_eq!(bot_0.output_high, Connection::Bin(0));
            assert_eq!(bot_0.value_high().unwrap(), 5);
            assert_eq!(bot_0.output_low, Connection::Bin(2));
            assert_eq!(bot_0.value_low().unwrap(), 3);

            let bot_1 = bots.iter().find(|bot| bot.id == 1).unwrap();
            assert_eq!(bot_1.output_low, Connection::Bin(1));
            assert_eq!(bot_1.value_low().unwrap(), 2);
        }
    }
}
