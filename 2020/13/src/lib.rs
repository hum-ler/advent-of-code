use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let (timestamp, bus_services) = parse_input_into_timestamp_and_bus_services(input)?;

        let Some(earliest_bus_service) = bus_services.iter().min_by_key(|&bus_service| {
            if *bus_service > timestamp {
                bus_service - timestamp
            } else if timestamp.is_multiple_of(*bus_service) {
                0
            } else {
                bus_service - timestamp % bus_service
            }
        }) else {
            bail!("Cannot find earliest bus service");
        };

        let waiting_time = if *earliest_bus_service > timestamp {
            earliest_bus_service - timestamp
        } else if timestamp.is_multiple_of(*earliest_bus_service) {
            0
        } else {
            earliest_bus_service - timestamp % earliest_bus_service
        };

        Ok(earliest_bus_service * waiting_time)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        // See https://en.wikipedia.org/wiki/Chinese_remainder_theorem and
        // https://en.wikipedia.org/wiki/Modular_multiplicative_inverse.
        //
        // All the bus services are pairwise coprime. In fact, they are all prime nums.

        let lines = input.lines().collect::<Vec<_>>();
        if lines.len() != 2 {
            bail!("Invalid input: {}", input);
        }

        find_departure_timestamp(lines[1])
    }

    fn parse_input_into_timestamp_and_bus_services(input: &str) -> Result<(u64, Vec<u64>)> {
        let lines = input.lines().collect::<Vec<_>>();
        if lines.len() != 2 {
            bail!("Invalid input: {}", input);
        }

        let timestamp = lines[0].parse()?;

        let bus_services = lines[1]
            .split_terminator(',')
            .filter(|token| *token != "x")
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        Ok((timestamp, bus_services))
    }

    fn find_departure_timestamp(input: &str) -> Result<u64> {
        let bus_services = parse_input_into_bus_services_with_positions(input)?;

        let (bus_services, remainders): (Vec<u64>, Vec<u64>) = bus_services
            .iter()
            .enumerate()
            .filter_map(|(index, bus_service)| {
                let Some(bus_service) = bus_service else {
                    return None;
                };

                //   |<------ bus_service (modulus) ------>|
                //   |<-- remainder at t -->|<-- offset -->|
                //   |                      |              |
                // --|----------------------|--------------|--> time
                //                          t         t + offset

                let offset = index as u64 % bus_service;

                Some((*bus_service, bus_service - offset))
            })
            .unzip();

        let modulus = bus_services.iter().product::<u64>();

        let sub_moduli = bus_services
            .iter()
            .map(|bus_service| modulus / bus_service)
            .collect::<Vec<_>>();

        let inverses = sub_moduli
            .iter()
            .enumerate()
            .map(|(index, sub_modulus)| {
                let sub_modulus = i64::try_from(*sub_modulus)?;

                modular_inverse(sub_modulus, bus_services[index]).with_context(|| {
                    format!(
                        "Cannot find modular multiplicative inverse of {} (mod {})",
                        sub_modulus, bus_services[index]
                    )
                })
            })
            .collect::<Result<Vec<_>>>()?;

        let timestamp = (0..bus_services.len())
            .map(|index| remainders[index] * sub_moduli[index] * inverses[index])
            .sum::<u64>();

        Ok(timestamp % modulus)
    }

    fn parse_input_into_bus_services_with_positions(input: &str) -> Result<Vec<Option<u64>>> {
        input
            .split_terminator(',')
            .map(|token| {
                if token == "x" {
                    Ok(None)
                } else {
                    match token.parse::<u64>() {
                        Ok(bus_service) => Ok(Some(bus_service)),
                        Err(error) => Err(error.into()),
                    }
                }
            })
            .collect()
    }

    /// Finds the modular multiplicative inverse of a (mod n).
    fn modular_inverse(a: i64, n: u64) -> Option<u64> {
        // See https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm.

        if n <= 1 {
            return None;
        }
        let Ok(n) = i64::try_from(n) else {
            return None;
        };

        let a = a % n;
        if a == 0 {
            return None;
        }

        let mut t = 0;
        let mut next_t = 1;
        let mut r = n;
        let mut next_r = a;

        while next_r != 0 {
            let quotient = r / next_r;

            (t, next_t) = (next_t, t - quotient * next_t);
            (r, next_r) = (next_r, r - quotient * next_r)
        }

        if r > 1 {
            None
        } else if t < 0 {
            Some((t + n) as u64)
        } else {
            Some(t as u64)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"939
7,13,x,x,59,x,31,19";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 295);
        }

        #[test]
        fn example_2_a() {
            assert_eq!(part_2(INPUT).unwrap(), 1068781);
        }

        #[test]
        fn example_2_b() {
            assert_eq!(find_departure_timestamp("17,x,13,19").unwrap(), 3417);
            assert_eq!(find_departure_timestamp("67,7,59,61").unwrap(), 754018);
            assert_eq!(find_departure_timestamp("67,x,7,59,61").unwrap(), 779210);
            assert_eq!(find_departure_timestamp("67,7,x,59,61").unwrap(), 1261476);
            assert_eq!(
                find_departure_timestamp("1789,37,47,1889").unwrap(),
                1202161486
            );
        }

        #[test]
        fn test_2() {
            assert_eq!(modular_inverse(4, 7).unwrap(), 2);
            assert_eq!(modular_inverse(-3, 7).unwrap(), 2);
            assert_eq!(modular_inverse(27, 59).unwrap(), 35);
            assert_eq!(modular_inverse(21, 31).unwrap(), 3);
            assert_eq!(modular_inverse(18, 19).unwrap(), 18);

            assert!(modular_inverse(0, 3).is_none());
            assert!(modular_inverse(6, 3).is_none());
            assert!(modular_inverse(-6, 3).is_none());
        }
    }
}
