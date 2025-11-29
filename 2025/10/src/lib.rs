use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Context, Result, anyhow, bail};
    use good_lp::{Expression, SolverModel, constraint, default_solver, variables};
    use pathfinding::prelude::bfs;
    use z3::{SatResult, Solver, ast::Int};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let machines = input
            .lines()
            .map(str::parse::<Machine>)
            .collect::<Result<Vec<_>>>()?;

        machines.iter().map(init_machine).sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let machines = input
            .lines()
            .map(str::parse::<Machine>)
            .collect::<Result<Vec<_>>>()?;

        machines.iter().map(reach_joltage_requirements_cbc).sum()
    }

    struct Machine {
        desired_state: Vec<bool>,
        buttons: Vec<Vec<usize>>,
        joltage_requirements: Vec<u32>,
    }

    impl FromStr for Machine {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((desired_state, buttons_joltage_requirements)) = s.split_once(' ') else {
                bail!(
                    "Cannot split input into desired state and buttons, joltage requirements: {}",
                    s
                );
            };

            let Some(desired_state) = desired_state
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
            else {
                bail!("Cannot extract desired state from input: {}", desired_state);
            };
            let desired_state = desired_state
                .chars()
                .map(|ch| match ch {
                    '.' => Ok(false),
                    '#' => Ok(true),
                    _ => Err(anyhow!("Invalid indicator light: {}", ch)),
                })
                .collect::<Result<Vec<_>>>()?;

            let Some((buttons, joltage_requirements)) =
                buttons_joltage_requirements.rsplit_once(' ')
            else {
                bail!(
                    "Cannot split input into buttons and joltage requirements: {}",
                    buttons_joltage_requirements
                );
            };

            let Some(buttons) = buttons
                .split_whitespace()
                .map(|s| s.strip_prefix('(').and_then(|s| s.strip_suffix(')')))
                .collect::<Option<Vec<_>>>()
            else {
                bail!("Cannot extract buttons from input: {}", buttons);
            };
            let buttons = buttons
                .into_iter()
                .map(|token| {
                    token
                        .split_terminator(',')
                        .map(str::parse)
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?;

            let Some(joltage_requirements) = joltage_requirements
                .strip_prefix('{')
                .and_then(|s| s.strip_suffix('}'))
            else {
                bail!(
                    "Cannot extract joltage requirements from input: {}",
                    joltage_requirements
                );
            };
            let joltage_requirements = joltage_requirements
                .split_terminator(',')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?;

            Ok(Self {
                desired_state,
                buttons,
                joltage_requirements,
            })
        }
    }

    /// Finds the min button presses required to init the machine to desired state.
    fn init_machine(machine: &Machine) -> Result<usize> {
        bfs(
            &vec![false; machine.desired_state.len()],
            |node| successors(node, &machine.buttons),
            |node| *node == machine.desired_state,
        )
        .map(|shortest_path| shortest_path.len() - 1)
        .context("Cannot find fewest button presses")
    }

    fn successors(node: &[bool], buttons: &[Vec<usize>]) -> Vec<Vec<bool>> {
        buttons
            .iter()
            .map(|button| {
                let mut node = node.to_vec();

                button
                    .iter()
                    .for_each(|&indicator_light| node[indicator_light] = !node[indicator_light]);

                node
            })
            .collect()
    }

    /// Finds the min button presses required to reach the machine's joltage requirements.
    ///
    /// Solves using CBC.
    fn reach_joltage_requirements_cbc(machine: &Machine) -> Result<u64> {
        // Set up the variables for button presses.
        variables! { variables: 0 <= button_presses[machine.buttons.len()] (integer) }
        let total_button_presses = button_presses.iter().sum::<Expression>();

        // Create a constaint for each joltage requirement.
        let constraints = machine
            .joltage_requirements
            .iter()
            .enumerate()
            .map(|(joltage_index, joltage_requirement)| {
                let contributing_button_presses = machine
                    .buttons
                    .iter()
                    .enumerate()
                    .filter_map(|(button_index, button)| {
                        button
                            .contains(&joltage_index)
                            .then_some(button_presses[button_index])
                    })
                    .sum::<Expression>();

                constraint!(contributing_button_presses == *joltage_requirement)
            })
            .collect::<Vec<_>>();

        let mut solver = variables
            .minimise(total_button_presses)
            .using(default_solver)
            .with_all(constraints);

        // Turn off logging, otherwise everything is dumped to stdout!
        solver.set_parameter("log", "0");

        Ok((solver.solve()?.model().obj_value().round() as i64).try_into()?)
    }

    /// Finds the min button presses required to reach the machine's joltage requirements.
    ///
    /// Solves using Z3.
    #[allow(dead_code)]
    fn reach_joltage_requirements_z3(machine: &Machine) -> Result<u64> {
        let buttons = (0..machine.buttons.len())
            .map(|button| Int::fresh_const(&format!("{}", button)))
            .collect::<Vec<_>>();

        let Some(total_button_presses) = buttons.iter().cloned().reduce(|acc, button| acc + button)
        else {
            bail!("Cannot create AST for total button presses");
        };

        let solver = Solver::new();

        // Must be 0 or positive integer.
        for button in &buttons {
            solver.assert(button.ge(Int::from(0)));
        }

        // Set up buttons that contribute to each joltage level in the requirements.
        for joltage_index in 0..machine.joltage_requirements.len() {
            let Some(contributing_button_presses) = (0..machine.buttons.len())
                .filter(|button_index| machine.buttons[*button_index].contains(&joltage_index))
                .map(|index| &buttons[index])
                .cloned()
                .reduce(|acc, button| acc + button)
            else {
                bail!("Cannot create AST for contributing button presses");
            };

            solver.assert(
                contributing_button_presses
                    .eq(Int::from(machine.joltage_requirements[joltage_index])),
            );
        }

        let mut min_button_presses = None;

        while solver.check() == SatResult::Sat
            && let Some(model) = solver.get_model()
            && let Some(sum) = model.eval(&total_button_presses, true)
        {
            min_button_presses = sum.as_u64();

            // Narrow down the criteria.
            solver.assert(total_button_presses.lt(&sum));
        }

        min_button_presses.context("Cannot find min button presses")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 7);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 33);
        }
    }
}
