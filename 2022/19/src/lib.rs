use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{array, cmp::max, collections::HashMap, iter};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let blueprints = input
            .lines()
            .map(parse_input_into_blueprint)
            .collect::<Result<Vec<_>>>()?;

        blueprints
            .into_iter()
            .enumerate()
            .map(|(index, blueprint)| {
                let index = u32::try_from(index)? + 1;
                let max_geodes = max_geodes(blueprint, 24)
                    .with_context(|| format!("Cannot get max geodes for blueprint: {}", index))?;

                Ok(index * max_geodes)
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let blueprints = input
            .lines()
            .map(parse_input_into_blueprint)
            .collect::<Result<Vec<_>>>()?;

        blueprints
            .into_iter()
            .take(3)
            .map(|blueprint| max_geodes(blueprint, 32))
            .product::<Option<u32>>()
            .context("Cannot get product of max geodes")
    }

    /// [ore, clay, obsidian, geode]
    type Resources = [u32; 4];

    /// [ore_cost, clay_cost, obsidian_cost]
    type Cost = [u32; 3];

    /// [ore_robot, clay_robot, obsidian_robot, geode_robot]
    type Robots = [u32; 4];

    /// [ore_robot_cost, clay_robot_cost, obsidian_robot_cost, geode_robot_cost, max_cost]
    ///
    /// max_cost is the maximum value of each resource from the robot costs. Basically it provides a
    /// hint as to when to stop adding robots that produce a certain resource. Because we can only
    /// build 1 robot per minute, we can only consume up to the maximum amount of that resource per
    /// minute, so producing more is useless.
    type Blueprint = [Cost; 5];

    fn parse_input_into_blueprint(input: &str) -> Result<Blueprint> {
        let tokens = input.split_terminator(" Each ").collect::<Vec<_>>();
        if tokens.len() != 5 {
            bail!("Unexpected input: {}", input);
        }

        let Some(ore_robot_ore_cost) = tokens[1]
            .strip_prefix("ore robot costs ")
            .and_then(|s| s.strip_suffix(" ore."))
        else {
            bail!("Cannot extract ore robot ore cost: {}", tokens[1]);
        };
        let ore_robot_ore_cost = ore_robot_ore_cost.parse()?;
        let ore_robot_cost = [ore_robot_ore_cost, 0, 0];

        let Some(clay_robot_ore_cost) = tokens[2]
            .strip_prefix("clay robot costs ")
            .and_then(|s| s.strip_suffix(" ore."))
        else {
            bail!("Cannot extract clay robot ore cost: {}", tokens[2]);
        };
        let clay_robot_ore_cost = clay_robot_ore_cost.parse()?;
        let clay_robot_cost = [clay_robot_ore_cost, 0, 0];

        let Some((obsidian_robot_ore_cost, obsidian_robot_clay_cost)) = tokens[3]
            .strip_prefix("obsidian robot costs ")
            .and_then(|s| s.strip_suffix(" clay."))
            .and_then(|s| s.split_once(" ore and "))
        else {
            bail!(
                "Cannot split input into obsidian robot ore and clay costs: {}",
                tokens[3]
            );
        };
        let obsidian_robot_ore_cost = obsidian_robot_ore_cost.parse()?;
        let obsidian_robot_clay_cost = obsidian_robot_clay_cost.parse()?;
        let obsidian_robot_cost = [obsidian_robot_ore_cost, obsidian_robot_clay_cost, 0];

        let Some((geode_robot_ore_cost, geode_robot_obsidian_cost)) = tokens[4]
            .strip_prefix("geode robot costs ")
            .and_then(|s| s.strip_suffix(" obsidian."))
            .and_then(|s| s.split_once(" ore and "))
        else {
            bail!(
                "Cannot split input into geode robot ore and obsidian costs: {}",
                tokens[4]
            );
        };
        let geode_robot_ore_cost = geode_robot_ore_cost.parse()?;
        let geode_robot_obsidian_cost = geode_robot_obsidian_cost.parse()?;
        let geode_robot_cost = [geode_robot_ore_cost, 0, geode_robot_obsidian_cost];

        let max_cost = [
            max(
                ore_robot_ore_cost,
                max(
                    clay_robot_ore_cost,
                    max(obsidian_robot_ore_cost, geode_robot_ore_cost),
                ),
            ),
            obsidian_robot_clay_cost,
            geode_robot_obsidian_cost,
        ];

        Ok([
            ore_robot_cost,
            clay_robot_cost,
            obsidian_robot_cost,
            geode_robot_cost,
            max_cost,
        ])
    }

    /// Finds the maximum number of geodes that can be produced from the given [Blueprint] in
    /// total_time minutes.
    fn max_geodes(blueprint: Blueprint, total_time: u32) -> Option<u32> {
        max_geodes_helper(
            State::new(total_time),
            &blueprint,
            &mut Default::default(),
            &mut Default::default(),
        )
    }

    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct State {
        time_left: u32,
        resources: Resources,
        robots: Robots,
    }

    impl State {
        fn new(time_left: u32) -> Self {
            Self {
                time_left,
                resources: Default::default(),
                robots: [1, 0, 0, 0],
            }
        }
    }

    fn max_geodes_helper(
        state: State,
        blueprint: &Blueprint,
        cache: &mut HashMap<State, Option<u32>>,
        max_geodes_so_far: &mut Option<u32>,
    ) -> Option<u32> {
        if let Some(max_geodes) = cache.get(&state) {
            return *max_geodes;
        }

        if state.time_left == 0 {
            // Update max_geodes_so_far if applicable.
            *max_geodes_so_far = max_geodes_so_far
                .map(|max_geodes| max(max_geodes, state.resources[3]))
                .or(Some(state.resources[3]));

            return *cache.entry(state).or_insert(Some(state.resources[3]));
        }

        // Abort early if we can no longer reach max_geodes_so_far.
        if max_geodes_so_far.is_some_and(|max_geodes| {
            // Assuming we add a new geode robot every minute after this (n, n + 1, n + 2, ...):
            // - there are state.time_left (the num of minutes) terms in the sequence;
            // - the first term in the sequence is state.robots[3] (the curr num of geode robots);
            // - remember to add state.resources[3] (the geodes already produced).
            state.time_left * (2 * state.robots[3] + state.time_left - 1) / 2 + state.resources[3]
                < max_geodes
        }) {
            return *cache.entry(state).or_insert(None);
        }

        let max_geodes = (0..4)
            .rev() // prioritise adding a later robot
            // Add a robot if able to.
            .map(|index| {
                // Don't build any more ore-, clay-, or obsidian robots if we are already at the
                // production level to create any robot we want.
                if index < 3 && state.robots[index] >= blueprint[4][index] {
                    None
                } else {
                    consume_resources(blueprint[index], state.resources).map(|resources| {
                        let mut robots = state.robots;
                        robots[index] += 1;

                        State {
                            time_left: state.time_left.saturating_sub(1),
                            resources: produce_resources(state.robots, resources),
                            robots,
                        }
                    })
                }
            })
            // Don't add any robots.
            .chain(iter::once(Some(State {
                time_left: state.time_left.saturating_sub(1),
                resources: produce_resources(state.robots, state.resources),
                ..state
            })))
            .flatten()
            .flat_map(|state| max_geodes_helper(state, blueprint, cache, max_geodes_so_far))
            .max();

        *cache.entry(state).or_insert(max_geodes)
    }

    /// Calculates the new [Resources] based on the number of [Robots].
    fn produce_resources(robots: Robots, resources: Resources) -> Resources {
        array::from_fn(|index| robots[index] + resources[index])
    }

    /// Calculates the new [Resources] if the [Cost] requirement is met.
    ///
    /// Returns None if the requirement cannot be fulfilled.
    fn consume_resources(robot_cost: Cost, resources_avail: Resources) -> Option<Resources> {
        (resources_avail[0] >= robot_cost[0]
            && resources_avail[1] >= robot_cost[1]
            && resources_avail[2] >= robot_cost[2])
            .then(|| {
                [
                    resources_avail[0].saturating_sub(robot_cost[0]),
                    resources_avail[1].saturating_sub(robot_cost[1]),
                    resources_avail[2].saturating_sub(robot_cost[2]),
                    resources_avail[3],
                ]
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"Blueprint 1: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.
Blueprint 2: Each ore robot costs 2 ore. Each clay robot costs 3 ore. Each obsidian robot costs 3 ore and 8 clay. Each geode robot costs 3 ore and 12 obsidian.";

        #[test]
        #[ignore = "slow"]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 33);
        }

        #[test]
        #[ignore = "slow"]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 56 * 62);
        }
    }
}
