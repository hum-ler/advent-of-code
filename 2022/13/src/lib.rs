use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, str::FromStr};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let pairs = parse_input_into_pairs(input)?;

        Ok(pairs
            .into_iter()
            .enumerate()
            .filter_map(|(index, (left, right))| (left <= right).then_some(index + 1))
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let divider_2 = Packet::List(vec![Packet::List(vec![Packet::Integer(2)])]);
        let divider_6 = Packet::List(vec![Packet::List(vec![Packet::Integer(6)])]);

        let mut packets = input
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::parse::<Packet>)
            .collect::<Result<Vec<_>>>()?;
        packets.extend([divider_2.clone(), divider_6.clone()]);

        packets.sort_unstable();

        let Some(divider_2_pos) = packets.iter().position(|packet| *packet == divider_2) else {
            bail!("Cannot find position of divider 2");
        };
        let Some(divider_6_pos) = packets.iter().position(|packet| *packet == divider_6) else {
            bail!("Cannot find position of divider 6");
        };

        Ok((divider_2_pos + 1) * (divider_6_pos + 1))
    }

    #[derive(Clone, Eq, PartialEq)]
    enum Packet {
        List(Vec<Packet>),
        Integer(u8),
    }

    impl FromStr for Packet {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Not ASCII input");
            }

            if !s.starts_with('[') || !s.ends_with(']') {
                bail!("Not a list");
            }

            let Some(mut content) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
                bail!("Cannot strip brackets");
            };

            let mut elements = Vec::new();

            while !content.is_empty() {
                if content.starts_with(',') {
                    content = &content[1..];
                } else if content.starts_with("10") {
                    // 10 is the only double-digit number.
                    elements.push(Self::Integer(10));

                    content = &content[2..];
                } else if content.starts_with(|ch: char| ch.is_ascii_digit()) {
                    let integer = content[..1].parse()?;

                    elements.push(Self::Integer(integer));

                    content = &content[1..];
                } else if content.starts_with('[') {
                    let Some(close_pos) = Self::find_close_bracket(content) else {
                        bail!("Cannot get close bracket position: {}", s);
                    };

                    elements.push(content[..close_pos + 1].parse()?);

                    content = &content[close_pos + 1..];
                } else {
                    bail!("Invalid content: {}", content);
                }
            }

            Ok(Self::List(elements))
        }
    }

    impl Ord for Packet {
        fn cmp(&self, other: &Self) -> Ordering {
            match (self, other) {
                (Self::Integer(x), Self::Integer(y)) => x.cmp(y),
                (Self::Integer(_), Self::List(_)) => Self::List(vec![self.clone()]).cmp(other),
                (Self::List(_), Self::Integer(_)) => self.cmp(&Self::List(vec![other.clone()])),
                (Self::List(v1), Self::List(v2)) => {
                    // Compare up to the length of the shortest Vec.
                    for (left, right) in v1.iter().zip(v2) {
                        if left.cmp(right) != Ordering::Equal {
                            return left.cmp(right);
                        }
                    }

                    // All elements are equal so far, so we compare the lengths.
                    v1.len().cmp(&v2.len())
                }
            }
        }
    }

    impl PartialOrd for Packet {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Packet {
        fn find_close_bracket(input: &str) -> Option<usize> {
            if !input.starts_with('[') {
                return None;
            }

            let mut nested_level = 0u32;
            for (index, ch) in input.char_indices() {
                match ch {
                    '[' => nested_level += 1,
                    ']' => {
                        // The base level is 1 (for the open bracket at position 0).
                        if nested_level == 1 {
                            return Some(index);
                        } else {
                            nested_level = nested_level.checked_sub(1)?;
                        }
                    }
                    _ => {}
                }
            }

            None
        }
    }

    type Pair = (Packet, Packet);

    fn parse_input_into_pairs(input: &str) -> Result<Vec<Pair>> {
        input
            .split_terminator("\n\n")
            .map(|chunk| {
                let lines = chunk.lines().collect::<Vec<_>>();
                if lines.len() != 2 {
                    bail!("Invalid pair: {}", chunk);
                }

                let left = lines[0].parse()?;
                let right = lines[1].parse()?;

                Ok((left, right))
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"[1,1,3,1,1]
[1,1,5,1,1]

[[1],[2,3,4]]
[[1],4]

[9]
[[8,7,6]]

[[4,4],4,4]
[[4,4],4,4,4]

[7,7,7,7]
[7,7,7]

[]
[3]

[[[]]]
[[]]

[1,[2,[3,[4,[5,6,7]]]],8,9]
[1,[2,[3,[4,[5,6,0]]]],8,9]";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 13);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 140);
        }
    }
}
