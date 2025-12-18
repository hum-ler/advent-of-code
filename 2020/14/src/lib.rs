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

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let mut mask = Mask36Bit::default();
        let mut mem: HashMap<u32, u64> = Default::default();

        for line in input.lines() {
            if line.starts_with("mask = ") {
                let Some(line) = line.strip_prefix("mask = ") else {
                    bail!("Cannot extract mask from input: {}", line);
                };

                mask = line.parse()?;
            } else if line.starts_with("mem[") {
                let Some((address, value)) =
                    line.strip_prefix("mem[").and_then(|s| s.split_once("] = "))
                else {
                    bail!("Cannot split input into address and value: {}", line);
                };

                let address = address.parse()?;
                let value = value.parse()?;

                *mem.entry(address).or_default() = mask.apply(value);
            } else {
                bail!("Invalid input: {}", line);
            }
        }

        Ok(mem.into_values().sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let mut decoder = MemoryAddressDecoder::default();
        let mut mem: HashMap<u64, u64> = Default::default();

        for line in input.lines() {
            if line.starts_with("mask = ") {
                let Some(line) = line.strip_prefix("mask = ") else {
                    bail!("Cannot extract decoder from input: {}", line);
                };

                decoder = line.parse()?;
            } else if line.starts_with("mem[") {
                let Some((address, value)) =
                    line.strip_prefix("mem[").and_then(|s| s.split_once("] = "))
                else {
                    bail!("Cannot split input into address and value: {}", line);
                };

                let address = address.parse()?;
                let value = value.parse()?;

                for address in decoder.decode(address) {
                    *mem.entry(address).or_default() = value;
                }
            } else {
                bail!("Invalid input: {}", line);
            }
        }

        Ok(mem.into_values().sum())
    }

    struct Mask36Bit {
        clear_bits: u64,
        set_bits: u64,
    }

    impl Default for Mask36Bit {
        fn default() -> Self {
            Self {
                clear_bits: u64::MAX << 36,
                set_bits: Default::default(),
            }
        }
    }

    impl FromStr for Mask36Bit {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut clear_bits = u64::MAX << 36;
            let mut set_bits = 0;

            for (index, ch) in s.char_indices() {
                match ch {
                    '0' => clear_bits |= 1 << (35 - index),
                    '1' => set_bits |= 1 << (35 - index),
                    'X' => {}
                    _ => bail!("Invalid bit: {}", ch),
                }
            }

            Ok(Self {
                clear_bits,
                set_bits,
            })
        }
    }

    impl Mask36Bit {
        fn apply(&self, mut num: u64) -> u64 {
            num &= !self.clear_bits;
            num |= self.set_bits;

            num
        }
    }

    #[derive(Default)]
    struct MemoryAddressDecoder {
        set_bits: u64,
        masks: Vec<Mask36Bit>,
    }

    impl FromStr for MemoryAddressDecoder {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut set_bits = 0;
            let mut masks = Vec::new();

            for (index, ch) in s.char_indices() {
                match ch {
                    '1' => set_bits |= 1 << (35 - index),
                    '0' | 'X' => {}
                    _ => bail!("Invalid bit: {}", ch),
                }
            }

            // Use 'R' to represent an 'X' in the original mask. These are the positions that need
            // to be turned into '0' + '1' pairs to be fed to Mask36Bit. The original '0's and '1's
            // are changed to 'X's so that they will not be modified by Mask36Bit.
            let doctored_mask = s.replace('X', "R").replace(['0', '1'], "X");
            let mut stack = vec![doctored_mask];

            while let Some(mask) = stack.pop() {
                if !mask.contains('R') {
                    masks.push(mask.parse()?);

                    continue;
                }

                stack.push(mask.replacen('R', "0", 1));
                stack.push(mask.replacen('R', "1", 1));
            }

            Ok(Self { set_bits, masks })
        }
    }

    impl MemoryAddressDecoder {
        fn decode(&self, mut address: u64) -> Vec<u64> {
            address |= self.set_bits;

            if self.masks.is_empty() {
                vec![address]
            } else {
                self.masks.iter().map(|mask| mask.apply(address)).collect()
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"mask = XXXXXXXXXXXXXXXXXXXXXXXXXXXXX1XXXX0X
mem[8] = 11
mem[7] = 101
mem[8] = 0";

            assert_eq!(part_1(input).unwrap(), 165);
        }

        #[test]
        fn example_2() {
            let input = r"mask = 000000000000000000000000000000X1001X
mem[42] = 100
mask = 00000000000000000000000000000000X0XX
mem[26] = 1";

            assert_eq!(part_2(input).unwrap(), 208);
        }
    }
}
