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

    pub(super) fn part_1(input: &str) -> Result<usize> {
        Ok(parse_input_into_separate_races(input)?
            .into_iter()
            .map(ways_of_winning)
            .product())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        Ok(ways_of_winning(parse_input_into_single_race(input)?))
    }

    /// (time, distance)
    type Race = (u64, u64);

    fn parse_input_into_separate_races(input: &str) -> Result<Vec<Race>> {
        let lines = input.lines().collect::<Vec<_>>();
        if lines.len() != 2
            || !lines[0].starts_with("Time: ")
            || !lines[1].starts_with("Distance: ")
        {
            bail!("Invalid input: {}", input);
        }

        let Some(times) = lines[0].strip_prefix("Time: ") else {
            bail!("Cannot extract times from input: {}", lines[0]);
        };
        let times = times
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        let Some(distances) = lines[1].strip_prefix("Distance: ") else {
            bail!("Cannot extract distances from input: {}", lines[1]);
        };
        let distances = distances
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()?;

        if times.len() != distances.len() {
            bail!("Times and distances don't match up");
        }

        Ok(times.into_iter().zip(distances).collect())
    }

    fn ways_of_winning(race: Race) -> usize {
        // To calculate the distance:
        //   d = (T - t) * t      where d = distance, t = button time, T = total time
        //
        // To win:
        //               d > D    where D = record distance
        //
        // =>     Tt - t^2 > D
        // => t^2 - Tt + D < 0
        //
        // =>            t = (T ± √(T^2 - 4D)) / 2

        let (total_time, record_distance) = race;
        let total_time = total_time as f64;
        let record_distance = record_distance as f64;

        let mut t_1 = (total_time - (total_time * total_time - 4.0 * record_distance).sqrt()) / 2.0;
        let mut t_2 = (total_time + (total_time * total_time - 4.0 * record_distance).sqrt()) / 2.0;

        // If the roots are ints, we need to actually beat the record.
        if (t_1 - t_1.round()).abs() < f64::EPSILON {
            t_1 += 1.0;
        }
        if (t_2 - t_2.round()).abs() < f64::EPSILON {
            t_2 -= 1.0;
        }

        t_2.floor() as usize - t_1.ceil() as usize + 1
    }

    fn parse_input_into_single_race(input: &str) -> Result<Race> {
        let lines = input.lines().collect::<Vec<_>>();
        if lines.len() != 2
            || !lines[0].starts_with("Time: ")
            || !lines[1].starts_with("Distance: ")
        {
            bail!("Invalid input: {}", input);
        }

        let Some(time) = lines[0].strip_prefix("Time: ").map(|s| s.replace(' ', "")) else {
            bail!("Cannot extract time from input");
        };
        let time = time.parse()?;

        let Some(distance) = lines[1]
            .strip_prefix("Distance: ")
            .map(|s| s.replace(' ', ""))
        else {
            bail!("Cannot extract distance from input");
        };
        let distance = distance.parse()?;

        Ok((time, distance))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "Time:      7  15   30
Distance:  9  40  200";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 288);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 71503);
        }
    }
}
