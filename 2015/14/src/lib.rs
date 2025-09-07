use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{max, min},
        collections::HashMap,
        str::FromStr,
    };

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        max_distance(input, 2503)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        max_score(input, 2503)
    }

    #[derive(Eq, Hash, PartialEq)]
    struct Reindeer {
        speed: u32,
        flight_duration: u32,

        /// The duration of one full cycle of flight followed by rest.
        period: u32,
    }

    impl FromStr for Reindeer {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((speed, durations)) = s.split_once(" km/s for ") else {
                bail!("Cannot split input into speed and durations: {}", s);
            };

            let Some((_, speed)) = speed.rsplit_once(" ") else {
                bail!("Cannot extract speed: {}", speed);
            };
            let speed = speed.parse()?;

            let Some((flight_duration, rest_duration)) = durations
                .strip_suffix(" seconds.")
                .and_then(|s| s.split_once(" seconds, but then must rest for "))
            else {
                bail!(
                    "Cannot split input into flight and rest durations: {}",
                    durations
                );
            };
            let flight_duration = flight_duration.parse()?;

            let rest_duration = rest_duration.parse::<u32>()?;
            let period = flight_duration + rest_duration;

            Ok(Self {
                speed,
                flight_duration,
                period,
            })
        }
    }

    impl Reindeer {
        /// Calculates the distance covered by the [Reindeer] after time (in seconds).
        fn distance(&self, time: u32) -> u32 {
            let complete_cycles = time / self.period;
            let remaining_seconds = time % self.period;

            let total_flight_time = complete_cycles * self.flight_duration
                + min(self.flight_duration, remaining_seconds);

            self.speed * total_flight_time
        }
    }

    /// Finds the distance covered by the winner (max distance).
    fn max_distance(input: &str, duration: u32) -> Result<u32> {
        let reindeers = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<Reindeer>>>()?;

        reindeers
            .into_iter()
            .map(|reindeer| reindeer.distance(duration))
            .max()
            .context("Cannot find max distance")
    }

    /// Finds the score of the winner (max time in the lead).
    fn max_score(input: &str, duration: u32) -> Result<u32> {
        let reindeers = input
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<Reindeer>>>()?;

        #[derive(Default)]
        struct CacheEntry {
            distance: u32,
            score: u32,
        }

        let mut cache = reindeers
            .iter()
            .map(|reindeer| (reindeer, Default::default()))
            .collect::<HashMap<_, CacheEntry>>();

        let mut max_score = 0;
        for time in 1..=duration {
            let mut max_distance = 0;

            // Pass 1: update distance.
            for (reindeer, cache_entry) in cache.iter_mut() {
                cache_entry.distance = reindeer.distance(time);

                max_distance = max(max_distance, cache_entry.distance);
            }

            // Pass 2: update score.
            cache.values_mut().for_each(|score| {
                if score.distance == max_distance {
                    score.score += 1;
                }

                max_score = max(max_score, score.score);
            });
        }

        Ok(max_score)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.
Dancer can fly 16 km/s for 11 seconds, but then must rest for 162 seconds.";

            assert_eq!(max_distance(input, 1000).unwrap(), 1120);
        }

        #[test]
        fn example_2() {
            let input = r"Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.
Dancer can fly 16 km/s for 11 seconds, but then must rest for 162 seconds.";

            assert_eq!(max_score(input, 1000).unwrap(), 689);
        }
    }
}
