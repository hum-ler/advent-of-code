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
        collections::{HashMap, HashSet},
        iter,
    };

    use anyhow::{Context, Result, bail};
    use itertools::Itertools;
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        // Valves that are 0 can be regarded as opened. We can consider this problem as:
        // 1. Finding the shortest path as we hop from closed value to closed valve.
        // 2. Finding the optimal order for the limited time.

        let valves = parse_input_into_valves(input)?;

        let state = State {
            time_left: 30,
            curr_valve: "AA",
            valves_left: valves
                .values()
                .filter(|valve| valve.flow_rate != 0)
                .map(|valve| valve.id)
                .collect(),
            total_flow_rate: 0,
            total_pressure_released: 0,
        };

        let travel_times = state
            .valves_left
            .iter()
            .chain(iter::once(&"AA"))
            .array_combinations()
            .filter_map(|[valve, other]| {
                find_travel_time(valve, other, &valves)
                    .map(|cost| [((*valve, *other), cost), ((*other, *valve), cost)])
            })
            .flatten()
            .collect::<HashMap<_, _>>();

        max_pressure_released(state, &valves, &travel_times)
            .map(|state| state.total_pressure_released)
            .context("Cannot find max pressure released")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        // We can regard this as performing 2 optimised runs of 26 minutes. Since each valve can
        // only be opened in either run, the 2 runs are effectively independent and we can execute
        // them one after the other.
        //
        // Unfortunately, this strategy does not work for the example because the number of valves
        // is too small and is exhausted under 26 minutes.

        let valves = parse_input_into_valves(input)?;

        let state = State {
            time_left: 26,
            curr_valve: "AA",
            valves_left: valves
                .values()
                .filter(|valve| valve.flow_rate != 0)
                .map(|valve| valve.id)
                .collect(),
            total_flow_rate: 0,
            total_pressure_released: 0,
        };

        let travel_times = state
            .valves_left
            .iter()
            .chain(iter::once(&"AA"))
            .array_combinations()
            .filter_map(|[valve, other]| {
                find_travel_time(valve, other, &valves)
                    .map(|cost| [((*valve, *other), cost), ((*other, *valve), cost)])
            })
            .flatten()
            .collect::<HashMap<_, _>>();

        // First run
        let Some(mut partial_run_state) = max_pressure_released(state, &valves, &travel_times)
        else {
            bail!("Cannot find max pressure released for first half of the run");
        };

        // Second run
        partial_run_state.curr_valve = "AA";
        partial_run_state.time_left = 26;
        partial_run_state.total_flow_rate = 0;

        max_pressure_released(partial_run_state, &valves, &travel_times)
            .map(|state| state.total_pressure_released)
            .context("Cannot find max pressure released")
    }

    /// Finds the max pressure released by dividing closed valves into 2 halves, find the optimal
    /// order separately and then combining the 2.
    ///
    /// For the example only. Cycles through all combinations of 2 halves.
    #[allow(dead_code)]
    fn split_run(input: &str) -> Result<u32> {
        let valves = parse_input_into_valves(input)?;

        let valves_left = valves
            .values()
            .filter(|valve| valve.flow_rate != 0)
            .map(|valve| valve.id)
            .collect::<HashSet<_>>();

        let travel_times = valves_left
            .iter()
            .chain(iter::once(&"AA"))
            .array_combinations()
            .filter_map(|[valve, other]| {
                find_travel_time(valve, other, &valves)
                    .map(|cost| [((*valve, *other), cost), ((*other, *valve), cost)])
            })
            .flatten()
            .collect::<HashMap<_, _>>();

        valves_left
            .iter()
            .combinations(valves_left.len() / 2)
            .map(|combi| {
                let first_half_valves_left = combi.into_iter().copied().collect::<HashSet<_>>();
                let second_half_valves_left = &valves_left - &first_half_valves_left;

                let first_half_state = State {
                    time_left: 26,
                    curr_valve: "AA",
                    valves_left: first_half_valves_left,
                    total_flow_rate: 0,
                    total_pressure_released: 0,
                };
                let first_half = max_pressure_released(first_half_state, &valves, &travel_times);

                let second_half_state = State {
                    time_left: 26,
                    curr_valve: "AA",
                    valves_left: second_half_valves_left,
                    total_flow_rate: 0,
                    total_pressure_released: 0,
                };
                let second_half = max_pressure_released(second_half_state, &valves, &travel_times);

                first_half.map_or(0, |state| state.total_pressure_released)
                    + second_half.map_or(0, |state| state.total_pressure_released)
            })
            .max()
            .context("Cannot find max pressure released")
    }

    struct Valve<'a> {
        id: &'a str,
        tunnels: Vec<&'a str>,
        flow_rate: u32,
    }

    impl<'a> TryFrom<&'a str> for Valve<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            let Some((id_flow_rate, tunnels)) = value
                .strip_prefix("Valve ")
                .and_then(|s| s.split_once("; "))
            else {
                bail!(
                    "Cannot split input into id, flow rate and tunnels: {}",
                    value
                );
            };

            let Some((id, flow_rate)) = id_flow_rate.split_once(" has flow rate=") else {
                bail!("Cannot split input into id and flow rate: {}", id_flow_rate);
            };

            let flow_rate = flow_rate.parse()?;

            let Some(tunnels) = (if tunnels.starts_with("tunnels ") {
                tunnels.strip_prefix("tunnels lead to valves ")
            } else {
                tunnels.strip_prefix("tunnel leads to valve ")
            }) else {
                bail!("Cannot extract tunnels from input: {}", tunnels);
            };

            let tunnels = tunnels.split_terminator(", ").collect::<Vec<_>>();

            Ok(Self {
                id,
                tunnels,
                flow_rate,
            })
        }
    }

    fn parse_input_into_valves(input: &str) -> Result<HashMap<&str, Valve<'_>>> {
        input
            .lines()
            .map(|line| {
                let valve = Valve::try_from(line)?;

                Ok((valve.id, valve))
            })
            .collect()
    }

    fn find_travel_time(from: &str, to: &str, valves: &HashMap<&str, Valve>) -> Option<u32> {
        bfs(&from, |node| successors(node, valves), |node| *node == to)
            .and_then(|v| v.len().checked_sub(1).map(|time| time as u32))
    }

    fn successors<'a>(node: &&str, valves: &HashMap<&'a str, Valve<'a>>) -> Vec<&'a str> {
        valves
            .get(node)
            .map(|valve| valve.tunnels.clone())
            .unwrap_or_default()
    }

    #[derive(Clone)]
    struct State<'a> {
        time_left: u32,
        curr_valve: &'a str,
        valves_left: HashSet<&'a str>,
        total_flow_rate: u32,
        total_pressure_released: u32,
    }

    /// Finds the max pressure that can be released in the given time.
    fn max_pressure_released<'a>(
        mut state: State<'a>,
        valves: &HashMap<&str, Valve<'_>>,
        travel_times: &HashMap<(&str, &str), u32>,
    ) -> Option<State<'a>> {
        if state.time_left == 0 {
            return Some(state);
        }

        if state.valves_left.is_empty() {
            // Use up the remaining time and return.
            state.total_pressure_released += state.total_flow_rate * state.time_left;

            return Some(state);
        }

        state
            .valves_left
            .iter()
            .filter_map(|dst| {
                let flow_rate = valves.get(dst).map(|valve| valve.flow_rate)?;
                let travel_time = *travel_times.get(&(state.curr_valve, *dst))?;

                let travel_and_open_time = travel_time + 1;

                // Check whether we have sufficient time left to travel to- and open this valve.
                if state.time_left >= travel_and_open_time {
                    // Open this valve and continue.

                    let mut valves_left = state.valves_left.clone();
                    valves_left.remove(dst);

                    let state = State {
                        time_left: state.time_left.saturating_sub(travel_and_open_time),
                        curr_valve: dst,
                        valves_left,
                        total_flow_rate: state.total_flow_rate + flow_rate,
                        total_pressure_released: state.total_pressure_released
                            + state.total_flow_rate * travel_and_open_time,
                    };

                    max_pressure_released(state, valves, travel_times)
                } else {
                    // Use up the remaining time and return.

                    Some(State {
                        total_pressure_released: state.total_pressure_released
                            + state.total_flow_rate * state.time_left,
                        ..state.clone()
                    })
                }
            })
            .max_by_key(|state| state.total_pressure_released)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Valve AA has flow rate=0; tunnels lead to valves DD, II, BB
Valve BB has flow rate=13; tunnels lead to valves CC, AA
Valve CC has flow rate=2; tunnels lead to valves DD, BB
Valve DD has flow rate=20; tunnels lead to valves CC, AA, EE
Valve EE has flow rate=3; tunnels lead to valves FF, DD
Valve FF has flow rate=0; tunnels lead to valves EE, GG
Valve GG has flow rate=0; tunnels lead to valves FF, HH
Valve HH has flow rate=22; tunnel leads to valve GG
Valve II has flow rate=0; tunnels lead to valves AA, JJ
Valve JJ has flow rate=21; tunnel leads to valve II";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 1651);
        }

        #[test]
        fn example_2() {
            assert_eq!(split_run(INPUT).unwrap(), 1707);
        }
    }
}
