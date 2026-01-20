use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let bits = parse_input_into_bits(input)?;

        let packet = parse_packet(&bits)?;

        Ok(version_sum(&packet))
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let bits = parse_input_into_bits(input)?;

        let packet = parse_packet(&bits)?;

        packet
            .eval()
            .ok_or_else(|| anyhow!("Cannot eval packet value"))
    }

    fn parse_input_into_bits(input: &str) -> Result<Vec<bool>> {
        Ok(input
            .chars()
            .map(|ch| match ch {
                '0' => Ok([false, false, false, false]),
                '1' => Ok([false, false, false, true]),
                '2' => Ok([false, false, true, false]),
                '3' => Ok([false, false, true, true]),
                '4' => Ok([false, true, false, false]),
                '5' => Ok([false, true, false, true]),
                '6' => Ok([false, true, true, false]),
                '7' => Ok([false, true, true, true]),
                '8' => Ok([true, false, false, false]),
                '9' => Ok([true, false, false, true]),
                'A' => Ok([true, false, true, false]),
                'B' => Ok([true, false, true, true]),
                'C' => Ok([true, true, false, false]),
                'D' => Ok([true, true, false, true]),
                'E' => Ok([true, true, true, false]),
                'F' => Ok([true, true, true, true]),
                _ => Err(anyhow!("Invalid input: {}", ch)),
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect())
    }

    fn bits_to_num(bits: &[bool]) -> Option<u64> {
        (bits.len() <= 64).then(|| bits.iter().fold(0, |acc, bit| (acc << 1) | *bit as u64))
    }

    fn bits_to_type_id(bits: &[bool]) -> Option<PacketType> {
        bits_to_num(bits).and_then(|d| match d {
            0 => Some(PacketType::Sum),
            1 => Some(PacketType::Product),
            2 => Some(PacketType::Min),
            3 => Some(PacketType::Max),
            4 => Some(PacketType::LiteralValue),
            5 => Some(PacketType::GreaterThan),
            6 => Some(PacketType::LessThan),
            7 => Some(PacketType::Eq),
            _ => None,
        })
    }

    fn bits_to_len_type_id(mut bits: &[bool]) -> Option<LenType> {
        if bits.is_empty() {
            return None;
        }

        let len_type_id = bits[0];
        bits = &bits[1..];

        if len_type_id {
            if bits.len() < 11 {
                return None;
            }
            let subpackets_count = bits_to_num(&bits[..11])?;

            Some(LenType::SubpacketsCount(subpackets_count))
        } else {
            if bits.len() < 15 {
                return None;
            }
            let subpackets_size = bits_to_num(&bits[..15])?;

            Some(LenType::SubpacketsSize(subpackets_size as usize))
        }
    }

    struct Packet {
        version: u64,
        type_id: PacketType,
        size: usize,
        payload: Payload,
    }

    impl Packet {
        fn eval(&self) -> Option<u64> {
            match self.type_id {
                PacketType::Sum => {
                    if let Payload::Subpackets(subpackets) = &self.payload {
                        subpackets.iter().map(Packet::eval).sum()
                    } else {
                        None
                    }
                }
                PacketType::Product => {
                    if let Payload::Subpackets(subpackets) = &self.payload {
                        subpackets.iter().map(Packet::eval).product()
                    } else {
                        None
                    }
                }
                PacketType::Min => {
                    if let Payload::Subpackets(subpackets) = &self.payload {
                        let subpackets_values = subpackets
                            .iter()
                            .map(Packet::eval)
                            .collect::<Option<Vec<_>>>()?;

                        subpackets_values.into_iter().min()
                    } else {
                        None
                    }
                }
                PacketType::Max => {
                    if let Payload::Subpackets(subpackets) = &self.payload {
                        let subpackets_values = subpackets
                            .iter()
                            .map(Packet::eval)
                            .collect::<Option<Vec<_>>>()?;

                        subpackets_values.into_iter().max()
                    } else {
                        None
                    }
                }
                PacketType::LiteralValue => {
                    if let Payload::LiteralValue(value) = self.payload {
                        Some(value)
                    } else {
                        None
                    }
                }
                PacketType::GreaterThan => {
                    if let Payload::Subpackets(subpackets) = &self.payload
                        && subpackets.len() == 2
                    {
                        Some((subpackets[0].eval()? > subpackets[1].eval()?) as u64)
                    } else {
                        None
                    }
                }
                PacketType::LessThan => {
                    if let Payload::Subpackets(subpackets) = &self.payload
                        && subpackets.len() == 2
                    {
                        Some((subpackets[0].eval()? < subpackets[1].eval()?) as u64)
                    } else {
                        None
                    }
                }
                PacketType::Eq => {
                    if let Payload::Subpackets(subpackets) = &self.payload
                        && subpackets.len() == 2
                    {
                        Some((subpackets[0].eval()? == subpackets[1].eval()?) as u64)
                    } else {
                        None
                    }
                }
            }
        }
    }

    /// The [Packet] type ID.
    enum PacketType {
        Sum,
        Product,
        Min,
        Max,
        LiteralValue,
        GreaterThan,
        LessThan,
        Eq,
    }

    /// The len type ID.
    enum LenType {
        /// Total size of subpackets.
        SubpacketsSize(usize),

        /// Num of subpackets.
        SubpacketsCount(u64),
    }

    /// The payload of a [Packet].
    enum Payload {
        /// [Packet] carries a literal value.
        LiteralValue(u64),

        /// [Packet] carries subpackets.
        Subpackets(Vec<Packet>),
    }

    /// Parses the given bits into a single [Packet].
    fn parse_packet(mut bits: &[bool]) -> Result<Packet> {
        if bits.len() < 3 {
            bail!("Cannot get version. Len remaining: {}", bits.len());
        }
        let Some(version) = bits_to_num(&bits[..3]) else {
            bail!("Cannot convert bits to version");
        };
        bits = &bits[3..];

        if bits.len() < 3 {
            bail!("Cannot get type ID. Len remaining: {}", bits.len());
        }
        let Some(type_id) = bits_to_type_id(&bits[..3]) else {
            bail!("Cannot convert bits to type ID");
        };
        bits = &bits[3..];

        let (payload, payload_size) = match type_id {
            PacketType::LiteralValue => parse_literal_value(bits),
            _ => parse_subpackets(bits),
        }?;

        let size = 6 + payload_size;

        Ok(Packet {
            version,
            type_id,
            size,
            payload,
        })
    }

    /// Parses the given bits into a single [Payload::LiteralValue].
    ///
    /// Returns the payload and its size.
    fn parse_literal_value(mut bits: &[bool]) -> Result<(Payload, usize)> {
        let mut size = 0;
        let mut value = 0;

        loop {
            if bits.len() < 5 {
                bail!("Cannot get next chunk. Len remaining: {}", bits.len());
            }
            let is_final_chunk = !bits[0];

            let Some(chunk) = bits_to_num(&bits[1..5]) else {
                bail!("Cannot convert bits to chunk");
            };

            bits = &bits[5..];

            size += 5;
            value = (value << 4) | chunk;

            if is_final_chunk {
                break;
            }
        }

        Ok((Payload::LiteralValue(value), size))
    }

    /// Parses the given bits into [Payload::Subpackets].
    ///
    /// Returns the payload and its size.
    fn parse_subpackets(mut bits: &[bool]) -> Result<(Payload, usize)> {
        let Some(len_type_id) = bits_to_len_type_id(bits) else {
            bail!("Cannot get len type ID");
        };

        let len_type_id_size = match len_type_id {
            LenType::SubpacketsSize(_) => 16,
            LenType::SubpacketsCount(_) => 12,
        };

        bits = &bits[len_type_id_size..];

        let (subpackets, subpackets_size) = match len_type_id {
            LenType::SubpacketsSize(subpackets_size) => {
                let subpackets = parse_subpackets_by_size(bits, subpackets_size)?;

                (subpackets, subpackets_size)
            }
            LenType::SubpacketsCount(subpackets_count) => {
                let subpackets = parse_subpackets_by_count(bits, subpackets_count)?;

                let subpackets_size = subpackets.iter().map(|subpacket| subpacket.size).sum();

                (subpackets, subpackets_size)
            }
        };

        let size = len_type_id_size + subpackets_size;

        Ok((Payload::Subpackets(subpackets), size))
    }

    /// Parses the given bits into subpackets whose sizes add up to size.
    ///
    /// bits should not include the preceding len type ID and value.
    fn parse_subpackets_by_size(mut bits: &[bool], size: usize) -> Result<Vec<Packet>> {
        let mut subpackets = Vec::new();

        // Make sure we have exactly the len that is requested.
        if bits.len() < size {
            bail!(
                "Cannot get subpackets (requested size: {}, actual len: {})",
                size,
                bits.len()
            );
        }
        bits = &bits[..size];

        while !bits.is_empty() {
            let subpacket = parse_packet(bits)?;

            if bits.len() < subpacket.size {
                bail!(
                    "Invalid subpacket size (remaining len: <= {}, reported size: {})",
                    bits.len(),
                    subpacket.size
                );
            }
            bits = &bits[subpacket.size..];

            subpackets.push(subpacket);
        }

        Ok(subpackets)
    }

    /// Parses the given bits into count subpackets.
    ///
    /// bits should not include the preceding len type ID and value.
    fn parse_subpackets_by_count(mut bits: &[bool], count: u64) -> Result<Vec<Packet>> {
        let mut subpackets = Vec::new();

        for _ in 0..count {
            let subpacket = parse_packet(bits)?;

            if bits.len() < subpacket.size {
                bail!(
                    "Invalid subpacket size (remaining len: <= {}, reported size: {})",
                    bits.len(),
                    subpacket.size
                );
            }
            bits = &bits[subpacket.size..];

            subpackets.push(subpacket);
        }

        Ok(subpackets)
    }

    /// Sums up all the version nums of the given [Packet] and its subpackets.
    fn version_sum(packet: &Packet) -> u64 {
        let payload_version_sum = if let Payload::Subpackets(subpackets) = &packet.payload {
            subpackets.iter().map(version_sum).sum()
        } else {
            0
        };

        payload_version_sum + packet.version
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("8A004A801A8002F478").unwrap(), 16);
            assert_eq!(part_1("620080001611562C8802118E34").unwrap(), 12);
            assert_eq!(part_1("C0015000016115A2E0802F182340").unwrap(), 23);
            assert_eq!(part_1("A0016C880162017C3686B18A3D4780").unwrap(), 31);
        }

        #[test]
        fn test_1_a() {
            let bits = parse_input_into_bits("D2FE28").unwrap();
            let packet = parse_packet(&bits).unwrap();

            assert_eq!(packet.eval().unwrap(), 2021);
        }

        #[test]
        fn test_1_b() {
            let bits = parse_input_into_bits("38006F45291200").unwrap();
            let packet = parse_packet(&bits).unwrap();

            if let Payload::Subpackets(subpackets) = packet.payload {
                assert_eq!(subpackets.len(), 2);

                assert_eq!(subpackets[0].eval().unwrap(), 10);
                assert_eq!(subpackets[1].eval().unwrap(), 20);
            } else {
                panic!("Unexpected payload");
            }
        }

        #[test]
        fn test_1_c() {
            let bits = parse_input_into_bits("EE00D40C823060").unwrap();
            let packet = parse_packet(&bits).unwrap();

            if let Payload::Subpackets(subpackets) = packet.payload {
                assert_eq!(subpackets.len(), 3);

                assert_eq!(subpackets[0].eval().unwrap(), 1);
                assert_eq!(subpackets[1].eval().unwrap(), 2);
                assert_eq!(subpackets[2].eval().unwrap(), 3);
            } else {
                panic!("Unexpected payload");
            }
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("C200B40A82").unwrap(), 3);
            assert_eq!(part_2("04005AC33890").unwrap(), 54);
            assert_eq!(part_2("880086C3E88112").unwrap(), 7);
            assert_eq!(part_2("CE00C43D881120").unwrap(), 9);
            assert_eq!(part_2("D8005AC2A8F0").unwrap(), 1);
            assert_eq!(part_2("F600BC2D8F").unwrap(), 0);
            assert_eq!(part_2("9C005AC2F8F0").unwrap(), 0);
            assert_eq!(part_2("9C0141080250320F1802104A08").unwrap(), 1);
        }
    }
}
