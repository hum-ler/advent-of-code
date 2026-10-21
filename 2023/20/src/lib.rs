use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut modules = parse_input_into_modules(input)?;

        let mut pulses = Default::default();

        for _ in 0..1000 {
            count_pulses(&mut modules, &mut pulses);
        }

        Ok(pulses.into_iter().product())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        // rx has a single src, which is a conjunction with 4 inputs. For a low pulse to reach rx,
        // all 4 inputs must be high. We can probably look into their cycles and find the LCM.

        let mut modules = parse_input_into_modules(input)?;

        find_low_pulse_to_rx(&mut modules)
    }

    /// {high => true, low => false}
    type Pulse = bool;

    enum Module<'a> {
        Broadcaster(Broadcaster<'a>),
        FlipFlop(FlipFlop<'a>),
        Conjunction(Conjunction<'a>),
    }

    #[derive(Default)]
    struct Broadcaster<'a> {
        outputs: Vec<&'a str>,
    }

    #[derive(Default)]
    struct FlipFlop<'a> {
        state: bool,
        outputs: Vec<&'a str>,
    }

    #[derive(Default)]
    struct Conjunction<'a> {
        states: HashMap<&'a str, Pulse>,
        outputs: Vec<&'a str>,
    }

    fn parse_input_into_modules(input: &str) -> Result<HashMap<&str, Module<'_>>> {
        let mut modules = input
            .lines()
            .map(|line| {
                let Some((name, _)) = line.split_once(" -> ") else {
                    bail!("Cannot extract name from input: {}", line);
                };

                if name.starts_with('%') {
                    let Some(name) = name.strip_prefix('%') else {
                        bail!("Cannot strip % from name: {}", name);
                    };

                    Ok((name, Module::FlipFlop(Default::default())))
                } else if name.starts_with('&') {
                    let Some(name) = name.strip_prefix('&') else {
                        bail!("Cannot strip & from name: {}", name);
                    };

                    Ok((name, Module::Conjunction(Default::default())))
                } else {
                    Ok((name, Module::Broadcaster(Default::default())))
                }
            })
            .collect::<Result<HashMap<_, _>>>()?;

        input.lines().try_for_each(|line| {
            let Some((name, outputs)) = line.split_once(" -> ") else {
                bail!("Cannot split input into name and outputs: {}", line);
            };

            for output in outputs.split_terminator(", ") {
                if name.starts_with('%') {
                    let Some(name) = name.strip_prefix('%') else {
                        bail!("Cannot strip % from name: {}", name);
                    };

                    let Some(Module::FlipFlop(flip_flop)) = modules.get_mut(name) else {
                        bail!("Cannot find flip-flop: {}", name);
                    };

                    flip_flop.outputs.push(output);
                } else if name.starts_with('&') {
                    let Some(name) = name.strip_prefix('&') else {
                        bail!("Cannot strip & from name: {}", name);
                    };

                    let Some(Module::Conjunction(conjunction)) = modules.get_mut(name) else {
                        bail!("Cannot find conjunction: {}", name);
                    };

                    conjunction.outputs.push(output);
                } else if let Some(Module::Broadcaster(broadcaster)) = modules.get_mut(name) {
                    broadcaster.outputs.push(output);
                } else {
                    unreachable!("Cannot find module: {}", name);
                }

                match modules.entry(output) {
                    Entry::Occupied(mut occupied_entry) => {
                        if let Module::Conjunction(conjunction) = occupied_entry.get_mut() {
                            let name = name.trim_start_matches('%').trim_start_matches('&');

                            conjunction.states.entry(name).or_default();
                        }
                    }
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert_entry(Module::Broadcaster(Default::default()));
                    }
                }
            }

            Ok(())
        })?;

        Ok(modules)
    }

    fn count_pulses(modules: &mut HashMap<&str, Module>, pulses: &mut [u32; 2]) {
        let mut pulse_queue = VecDeque::from([("button", "broadcaster", false)]);

        while let Some((src, dest, pulse)) = pulse_queue.pop_front() {
            pulses[pulse as usize] += 1;

            process_pulse(src, dest, pulse, modules, &mut pulse_queue);
        }
    }

    fn find_low_pulse_to_rx(modules: &mut HashMap<&str, Module>) -> Result<u64> {
        let Some((monitored_conjunction, mut monitored_inputs)) =
            modules.iter().find_map(|(name, module)| {
                if let Module::Conjunction(conjunction) = module
                    && conjunction.outputs.contains(&"rx")
                {
                    Some((
                        *name,
                        conjunction.states.keys().copied().collect::<HashSet<_>>(),
                    ))
                } else {
                    None
                }
            })
        else {
            bail!("Cannot find conjunction that outputs to rx");
        };

        let mut button_presses = 0;

        // Num of button presses when a monitored input is high. The order does not matter.
        let mut first_high_pulses = Vec::new();

        while !monitored_inputs.is_empty() {
            button_presses += 1;

            let mut pulse_queue = VecDeque::from([("button", "broadcaster", false)]);

            while let Some((src, dest, pulse)) = pulse_queue.pop_front() {
                if pulse && dest == monitored_conjunction && monitored_inputs.contains(&src) {
                    first_high_pulses.push(button_presses);
                    monitored_inputs.remove(src);
                }

                process_pulse(src, dest, pulse, modules, &mut pulse_queue);
            }
        }

        first_high_pulses
            .into_iter()
            .reduce(lcm)
            .context("Cannot reduce cycles to LCM")
    }

    /// Processes a single pulse (true => high pulse, false => low pulse) from `src` to `dest`.
    ///
    /// Pushes further output pulses into `pulse_queue`.
    fn process_pulse<'a>(
        src: &str,
        dest: &'a str,
        pulse: bool,
        modules: &mut HashMap<&str, Module<'a>>,
        pulse_queue: &mut VecDeque<(&'a str, &'a str, bool)>,
    ) {
        match modules.get_mut(dest) {
            Some(Module::Broadcaster(broadcaster)) => {
                pulse_queue.extend(
                    broadcaster
                        .outputs
                        .iter()
                        .map(|output| (dest, *output, pulse)),
                );
            }
            Some(Module::FlipFlop(flip_flop)) => {
                if !pulse {
                    flip_flop.state = !flip_flop.state;

                    pulse_queue.extend(
                        flip_flop
                            .outputs
                            .iter()
                            .map(|output| (dest, *output, flip_flop.state)),
                    );
                }
            }
            Some(Module::Conjunction(conjunction)) => {
                if let Some(state) = conjunction.states.get_mut(src) {
                    *state = pulse;
                } else {
                    unreachable!("Cannot find state {} in conjunction {}", src, dest);
                }

                let pulse = !conjunction.states.values().all(|state| *state);

                pulse_queue.extend(
                    conjunction
                        .outputs
                        .iter()
                        .map(|output| (dest, *output, pulse)),
                );
            }
            None => unreachable!("Cannot find module: {}", dest),
        }
    }

    fn lcm(a: u64, b: u64) -> u64 {
        a * b / gcd(a, b)
    }

    fn gcd(a: u64, b: u64) -> u64 {
        if b == 0 {
            return a;
        }

        gcd(b, a % b)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = "broadcaster -> a, b, c
%a -> b
%b -> c
%c -> inv
&inv -> a";

            assert_eq!(part_1(input).unwrap(), 32000000);
        }

        #[test]
        fn example_1_b() {
            let input = "broadcaster -> a
%a -> inv, con
&inv -> b
%b -> con
&con -> output";

            assert_eq!(part_1(input).unwrap(), 11687500);
        }
    }
}
