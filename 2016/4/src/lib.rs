use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashMap};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let rooms = input
            .lines()
            .map(Room::try_from)
            .collect::<Result<Vec<_>>>()?;

        Ok(rooms
            .into_iter()
            .filter_map(|room| {
                if room.is_real() {
                    Some(room.sector)
                } else {
                    None
                }
            })
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let rooms = input
            .lines()
            .map(Room::try_from)
            .collect::<Result<Vec<_>>>()?;

        rooms
            .into_iter()
            .filter(Room::is_real)
            .find_map(|room| {
                let real_name = room.real_name().ok()?;

                if real_name.contains("north") && real_name.contains("pole") {
                    Some(room.sector)
                } else {
                    None
                }
            })
            .ok_or(anyhow!("Cannot find real name containing north pole"))
    }

    struct Room<'a> {
        name: &'a str,
        sector: u32,
        checksum: &'a str,
    }

    impl<'a> TryFrom<&'a str> for Room<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((name_sector, checksum)) =
                value.strip_suffix(']').and_then(|s| s.split_once('['))
            else {
                return Err(anyhow!(
                    "Cannot split input into name, sector and checksum: {}",
                    value
                ));
            };

            let Some((name, sector)) = name_sector.rsplit_once('-') else {
                return Err(anyhow!(
                    "Cannot split input into name and sector: {}",
                    name_sector
                ));
            };

            let sector = sector.parse()?;

            Ok(Self {
                name,
                sector,
                checksum,
            })
        }
    }

    impl<'a> Room<'a> {
        fn is_real(&self) -> bool {
            let mut freq: HashMap<char, u8> = HashMap::new();
            self.name.chars().for_each(|ch| {
                if ch == '-' {
                    return;
                }

                *freq.entry(ch).or_default() += 1;
            });

            let mut freq = freq.into_iter().collect::<Vec<_>>();
            freq.sort_unstable_by(|a, b| match b.1.cmp(&a.1) {
                Ordering::Equal => a.0.cmp(&b.0),
                ord => ord,
            });

            self.checksum
                == freq
                    .into_iter()
                    .take(5)
                    .map(|tuple| tuple.0)
                    .collect::<String>()
        }

        fn real_name(&self) -> Result<String> {
            self.name
                .chars()
                .map(|ch| match ch {
                    '-' => Ok(' '),
                    'a'..='z' => {
                        lowercase_rot(ch, self.sector).ok_or(anyhow!("Cannot rotate ch: {}", ch))
                    }
                    _ => Err(anyhow!("Invalid ch: {}", ch)),
                })
                .collect()
        }
    }

    /// Rotates a lowercase alphabet by the given number.
    fn lowercase_rot(ch: char, by: u32) -> Option<char> {
        if !ch.is_ascii_lowercase() {
            return None;
        }

        let ch = (ch as u8 - b'a') as u32;
        let ch = (ch + by) % 26;
        char::from_u32(ch + b'a' as u32)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"aaaaa-bbb-z-y-x-123[abxyz]
a-b-c-d-e-f-g-h-987[abcde]
not-a-real-room-404[oarel]
totally-real-room-200[decoy]";

            assert_eq!(part_1(input).unwrap(), 1514);
        }

        #[test]
        fn example_2() {
            let room = Room {
                name: "qzmt-zixmtkozy-ivhz",
                sector: 343,
                checksum: "",
            };

            assert_eq!(room.real_name().unwrap(), "very encrypted name");
        }
    }
}
