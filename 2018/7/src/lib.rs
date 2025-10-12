use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{BTreeSet, HashMap};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let relationships = build_dependency_tree(input)?;

        let mut available_steps = relationships
            .iter()
            .filter_map(|(step, relationship)| relationship.dependencies.is_empty().then_some(step))
            .collect::<BTreeSet<_>>();

        let mut completed_steps = Vec::new();
        while let Some(available_step) = available_steps.pop_first() {
            completed_steps.push(available_step);

            for step in &relationships[available_step].dependents {
                if relationships[step]
                    .dependencies
                    .iter()
                    .all(|dependency| completed_steps.contains(&dependency))
                {
                    available_steps.insert(step);
                }
            }
        }

        Ok(completed_steps.into_iter().collect())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        construct(input, 5, 60)
    }

    #[derive(Default)]
    struct Relationship {
        dependencies: Vec<char>,
        dependents: Vec<char>,
    }

    fn build_dependency_tree(input: &str) -> Result<HashMap<char, Relationship>> {
        let mut relationships: HashMap<char, Relationship> = HashMap::new();

        for line in input.lines() {
            let Some((dependency, dependent)) = line
                .strip_prefix("Step ")
                .and_then(|s| s.strip_suffix(" can begin."))
                .and_then(|s| s.split_once(" must be finished before step "))
            else {
                return Err(anyhow!(
                    "Cannot split input into dependency and dependent: {}",
                    line
                ));
            };

            if dependency.len() != 1 {
                return Err(anyhow!("Invalid dependency: {}", dependency));
            }
            let Some(dependency) = dependency.chars().next() else {
                return Err(anyhow!(
                    "Cannot extract dependency from input: {}",
                    dependency
                ));
            };
            if !dependency.is_ascii_uppercase() {
                return Err(anyhow!("Invalid dependency: {}", dependency));
            }

            if dependent.len() != 1 {
                return Err(anyhow!("Invalid dependent: {}", dependent));
            }
            let Some(dependent) = dependent.chars().next() else {
                return Err(anyhow!(
                    "Cannot extract dependent from input: {}",
                    dependent
                ));
            };
            if !dependent.is_ascii_uppercase() {
                return Err(anyhow!("Invalid dependent: {}", dependent));
            }

            relationships
                .entry(dependent)
                .or_default()
                .dependencies
                .push(dependency);
            relationships
                .entry(dependency)
                .or_default()
                .dependents
                .push(dependent);
        }

        Ok(relationships)
    }

    #[derive(Clone, Copy)]
    struct WorkerSlot {
        step: char,
        time_left: u32,
    }

    fn construct(input: &str, additional_workers: usize, base_time: u32) -> Result<u32> {
        let mut workers: Vec<Option<WorkerSlot>> = vec![None; additional_workers + 1];

        let relationships = build_dependency_tree(input)?;

        let mut available_steps = relationships
            .iter()
            .filter_map(|(step, relationship)| {
                relationship.dependencies.is_empty().then_some(*step)
            })
            .collect::<BTreeSet<_>>();

        let mut completed_steps = Vec::new();
        let mut timer = 0;
        loop {
            for worker in workers.iter_mut() {
                // Handle work in progress.
                if let Some(WorkerSlot { step, time_left }) = worker {
                    if *time_left == 0 {
                        completed_steps.push(*step);

                        for dependent in &relationships[step].dependents {
                            if relationships[dependent]
                                .dependencies
                                .iter()
                                .all(|dependency| completed_steps.contains(dependency))
                            {
                                available_steps.insert(*dependent);
                            }
                        }

                        *worker = None;
                    } else {
                        *time_left -= 1;
                    }
                }

                // Look for another available step to work on.
                *worker = worker.or_else(|| {
                    available_steps.pop_first().map(|step| {
                        // Note that we always process time_left on the following second, so no need
                        // to add 1 to the value of step.
                        let time_left = base_time + (step as u8 - b'A') as u32;

                        WorkerSlot { step, time_left }
                    })
                });
            }

            if workers.iter().all(|worker| worker.is_none()) {
                break;
            }

            timer += 1;
        }

        Ok(timer)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"Step C must be finished before step A can begin.
Step C must be finished before step F can begin.
Step A must be finished before step B can begin.
Step A must be finished before step D can begin.
Step B must be finished before step E can begin.
Step D must be finished before step E can begin.
Step F must be finished before step E can begin.";

            assert_eq!(part_1(input).unwrap(), "CABDFE");
        }

        #[test]
        fn example_2() {
            let input = r"Step C must be finished before step A can begin.
Step C must be finished before step F can begin.
Step A must be finished before step B can begin.
Step A must be finished before step D can begin.
Step B must be finished before step E can begin.
Step D must be finished before step E can begin.
Step F must be finished before step E can begin.";

            assert_eq!(construct(input, 1, 0).unwrap(), 15);
        }
    }
}
