use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u64> {
        let devices = parse_input_into_devices(input)?;

        Ok(count_paths_from_device_to_device("you", "out", &devices))
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let devices = parse_input_into_devices(input)?;

        Ok(count_paths_from_svr_to_out_via_dac_and_fft(&devices))
    }

    fn parse_input_into_devices(input: &str) -> Result<HashMap<&str, HashSet<&str>>> {
        input
            .lines()
            .map(|line| {
                let Some((device, outputs)) = line.split_once(": ") else {
                    bail!("Cannot split input into device and outputs: {}", line);
                };

                let outputs = outputs.split_whitespace().collect::<HashSet<_>>();

                Ok((device, outputs))
            })
            .collect()
    }

    fn count_paths_from_device_to_device(
        from: &str,
        to: &str,
        devices: &HashMap<&str, HashSet<&str>>,
    ) -> u64 {
        let mut cache = HashMap::new();

        count_paths_from_device_to_device_helper(from, to, devices, &mut cache)
    }

    fn count_paths_from_device_to_device_helper<'a>(
        from: &'a str,
        to: &'a str,
        devices: &HashMap<&'a str, HashSet<&'a str>>,
        cache: &mut HashMap<(&'a str, &'a str), u64>,
    ) -> u64 {
        if cache.contains_key(&(from, to)) {
            return cache[&(from, to)];
        }

        if from == to {
            return 1;
        }

        if !devices.contains_key(&from) {
            return 0;
        }

        let paths = devices[&from]
            .iter()
            .map(|device| count_paths_from_device_to_device_helper(device, to, devices, cache))
            .sum();

        *cache.entry((from, to)).or_insert(paths)
    }

    fn count_paths_from_svr_to_out_via_dac_and_fft(devices: &HashMap<&str, HashSet<&str>>) -> u64 {
        let svr_to_dac = count_paths_from_device_to_device("svr", "dac", devices);
        let svr_to_fft = count_paths_from_device_to_device("svr", "fft", devices);
        let dac_to_fft = count_paths_from_device_to_device("dac", "fft", devices);
        let fft_to_dac = count_paths_from_device_to_device("fft", "dac", devices);
        let dac_to_out = count_paths_from_device_to_device("dac", "out", devices);
        let fft_to_out = count_paths_from_device_to_device("fft", "out", devices);

        svr_to_dac * dac_to_fft * fft_to_out + svr_to_fft * fft_to_dac * dac_to_out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

            assert_eq!(part_1(input).unwrap(), 5);
        }

        #[test]
        fn example_2() {
            let input = r"svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

            assert_eq!(part_2(input).unwrap(), 2);
        }
    }
}
