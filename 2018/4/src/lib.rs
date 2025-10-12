use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashMap, str::FromStr};

    use anyhow::{Result, anyhow};
    use chrono::{NaiveDate, TimeDelta};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        strategy_1(input)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        strategy_2(input)
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
    struct Timestamp {
        date: NaiveDate,

        /// The minute in the 0-th hour (0..=59).
        minute: Option<u8>,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Record {
        Shift(Timestamp, u32),
        Sleep(Timestamp),
        Wake(Timestamp),
    }

    impl FromStr for Record {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((timestamp, details)) = s.strip_prefix('[').and_then(|s| s.split_once("] "))
            else {
                return Err(anyhow!("Cannot split input into timestamp and details"));
            };

            let Some((date, time)) = timestamp.split_once(' ') else {
                return Err(anyhow!(
                    "Cannot split input into date and time: {}",
                    timestamp
                ));
            };

            let &[year, month, day] = date.split_terminator('-').collect::<Vec<_>>().as_slice()
            else {
                return Err(anyhow!(
                    "Cannot split input into year, month and day: {}",
                    date
                ));
            };
            let mut date = NaiveDate::from_ymd_opt(year.parse()?, month.parse()?, day.parse()?)
                .ok_or(anyhow!("Cannot convert date: {}", date))?;

            let Some((hour, minute)) = time.split_once(':') else {
                return Err(anyhow!("Cannot split input into hour and minute: {}", time));
            };
            let hour = hour.parse::<u8>()?;
            let minute = minute.parse::<u8>()?;

            match details {
                s if s.starts_with("Guard #") => {
                    let Some((guard_id, _)) =
                        s.strip_prefix("Guard #").and_then(|s| s.split_once(' '))
                    else {
                        return Err(anyhow!("Cannot extract guard ID from input: {}", s));
                    };
                    let guard_id = guard_id.parse()?;

                    // Check for shifts for the following day.
                    if hour == 23 {
                        date += TimeDelta::days(1);
                    }

                    Ok(Self::Shift(Timestamp { date, minute: None }, guard_id))
                }
                "falls asleep" => Ok(Self::Sleep(Timestamp {
                    date,
                    minute: Some(minute),
                })),
                "wakes up" => Ok(Self::Wake(Timestamp {
                    date,
                    minute: Some(minute),
                })),
                _ => Err(anyhow!("Invalid record: {}", details)),
            }
        }
    }

    impl Ord for Record {
        fn cmp(&self, other: &Self) -> Ordering {
            match self {
                Self::Shift(timestamp_1, _)
                | Self::Sleep(timestamp_1)
                | Self::Wake(timestamp_1) => match other {
                    Self::Shift(timestamp_2, _)
                    | Self::Sleep(timestamp_2)
                    | Self::Wake(timestamp_2) => timestamp_1.cmp(timestamp_2),
                },
            }
        }
    }

    impl PartialOrd for Record {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    fn strategy_1(input: &str) -> Result<u32> {
        let mut records = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;
        records.sort();

        let table = build_sleep_minute_table(&records)?;

        let Some((sleepiest_guard_id, sleepiest_guard_table)) = table
            .iter()
            .max_by_key(|(_, minutes)| minutes.iter().sum::<u32>())
        else {
            return Err(anyhow!("Cannot find guard that sleeps the most"));
        };

        let Some(sleepist_minute) = sleepiest_guard_table
            .iter()
            .enumerate()
            .max_by_key(|t| t.1)
            .map(|t| t.0)
        else {
            return Err(anyhow!("Cannot find minute that guard sleeps the most"));
        };

        Ok(sleepiest_guard_id * sleepist_minute as u32)
    }

    fn strategy_2(input: &str) -> Result<u32> {
        let mut records = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;
        records.sort();

        let table = build_sleep_minute_table(&records)?;

        let Some((sleepiest_guard_id, sleepiest_guard_table)) =
            table.iter().max_by_key(|(_, minutes)| minutes.iter().max())
        else {
            return Err(anyhow!(
                "Cannot find guard that sleeps most frequently at a specific minute"
            ));
        };

        let Some(sleepist_minute) = sleepiest_guard_table
            .iter()
            .enumerate()
            .max_by_key(|t| t.1)
            .map(|t| t.0)
        else {
            return Err(anyhow!("Cannot find minute that guard sleeps the most"));
        };

        Ok(sleepiest_guard_id * sleepist_minute as u32)
    }

    /// Builds a table of guard ID against the freq of the guard asleep at a specific minute.
    ///
    /// guard_id => minute => freq_guard_is_asleep
    fn build_sleep_minute_table(sorted_records: &[Record]) -> Result<HashMap<u32, [u32; 60]>> {
        let mut table: HashMap<u32, [u32; 60]> = HashMap::new();

        let mut curr_guard_id = 0;
        let mut curr_sleep_minute = 0;
        for record in sorted_records {
            match record {
                Record::Shift(_, guard_id) => curr_guard_id = *guard_id,
                Record::Sleep(timestamp) => {
                    if let Some(sleep_minute) = timestamp.minute {
                        curr_sleep_minute = sleep_minute;
                    } else {
                        return Err(anyhow!("Invalid sleep record: {:?}", record));
                    }
                }
                Record::Wake(timestamp) => {
                    if let Some(wake_minute) = timestamp.minute {
                        for minute in curr_sleep_minute..wake_minute {
                            table.entry(curr_guard_id).or_insert([0; 60])[minute as usize] += 1;
                        }
                    } else {
                        return Err(anyhow!("Invalid wake record: {:?}", record));
                    }
                }
            }
        }

        Ok(table)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up";

            assert_eq!(part_1(input).unwrap(), 240);
        }

        #[test]
        fn example_2() {
            let input = r"[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up";

            assert_eq!(part_2(input).unwrap(), 4455);
        }
    }
}
