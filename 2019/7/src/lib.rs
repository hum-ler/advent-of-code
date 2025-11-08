use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{sync::mpsc, thread};

    use anyhow::{Context, Result, anyhow, bail};
    use itertools::Itertools;

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let intcode = input.parse::<Intcode>()?;

        [0, 1, 2, 3, 4]
            .into_iter()
            .permutations(5)
            .map(|permutation| thruster_signal(&intcode, permutation))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .max()
            .context("Cannot get max thruster signal")
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        let intcode = input.parse::<Intcode>()?;

        [5, 6, 7, 8, 9]
            .into_iter()
            .permutations(5)
            .map(|permutation| thruster_signal_with_feedback(&intcode, permutation))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .max()
            .context("Cannot get max thruster signal")
    }

    /// Calculates the thruster signal produced by applying the given phase setting sequence on the
    /// given Intcode machine.
    fn thruster_signal(intcode: &Intcode, phase_setting_sequence: Vec<isize>) -> Result<isize> {
        phase_setting_sequence
            .into_iter()
            .try_fold(0, |acc, phase_setting| {
                let mut intcode = intcode.clone();

                intcode.input_array.push(phase_setting);
                intcode.input_array.push(acc);

                intcode.run()?;

                intcode
                    .output_array
                    .first()
                    .copied()
                    .context("Cannot get amplifier output")
            })
    }

    fn thruster_signal_with_feedback(
        intcode: &Intcode,
        phase_setting_sequence: Vec<isize>,
    ) -> Result<isize> {
        let (amp_a_sink, amp_a_stream) = mpsc::channel::<isize>();
        let (amp_b_sink, amp_b_stream) = mpsc::channel::<isize>();
        let (amp_c_sink, amp_c_stream) = mpsc::channel::<isize>();
        let (amp_d_sink, amp_d_stream) = mpsc::channel::<isize>();
        let (amp_e_sink, amp_e_stream) = mpsc::channel::<isize>();

        amp_a_sink.send(phase_setting_sequence[0])?;
        amp_b_sink.send(phase_setting_sequence[1])?;
        amp_c_sink.send(phase_setting_sequence[2])?;
        amp_d_sink.send(phase_setting_sequence[3])?;
        amp_e_sink.send(phase_setting_sequence[4])?;

        amp_a_sink.send(0)?;

        let mut amp_a = intcode.clone();
        let mut amp_b = intcode.clone();
        let mut amp_c = intcode.clone();
        let mut amp_d = intcode.clone();
        let mut amp_e = intcode.clone();

        amp_a.attach_streams(amp_a_stream, amp_b_sink);
        amp_b.attach_streams(amp_b_stream, amp_c_sink);
        amp_c.attach_streams(amp_c_stream, amp_d_sink);
        amp_d.attach_streams(amp_d_stream, amp_e_sink);
        amp_e.attach_streams(amp_e_stream, amp_a_sink);

        let amp_a_handle = thread::spawn(move || amp_a.run());
        let amp_b_handle = thread::spawn(move || amp_b.run());
        let amp_c_handle = thread::spawn(move || amp_c.run());
        let amp_d_handle = thread::spawn(move || amp_d.run());
        let amp_e_handle = thread::spawn(move || {
            amp_e.run()?;

            amp_e
                .output_array
                .last()
                .copied()
                .context("Cannot get last output")
        });

        if let Err(error) = amp_a_handle.join() {
            bail!("{:?}", error);
        }
        if let Err(error) = amp_b_handle.join() {
            bail!("{:?}", error);
        }
        if let Err(error) = amp_c_handle.join() {
            bail!("{:?}", error);
        }
        if let Err(error) = amp_d_handle.join() {
            bail!("{:?}", error);
        }
        amp_e_handle
            .join()
            .map_err(|error| anyhow!("{:?}", error))?
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                part_1("3,15,3,16,1002,16,10,16,1,16,15,15,4,15,99,0,0").unwrap(),
                43210
            );

            let input = "3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0";
            assert_eq!(part_1(input).unwrap(), 54321);

            let input = "3,31,3,32,1002,32,10,32,1001,31,-2,31,1007,31,0,33,1002,33,7,33,1,33,31,31,1,32,31,31,4,31,99,0,0,0";
            assert_eq!(part_1(input).unwrap(), 65210);
        }

        #[test]
        fn example_2() {
            let input = "3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5";
            assert_eq!(part_2(input).unwrap(), 139629729);

            let input = "3,52,1001,52,-5,52,3,53,1,52,56,54,1007,54,5,55,1005,55,26,1001,54,-5,54,1105,1,12,1,53,54,53,1008,54,0,55,1001,55,1,55,2,53,55,53,4,53,1001,56,-1,56,1005,56,6,99,0,0,0,0,10";
            assert_eq!(part_2(input).unwrap(), 18216);
        }
    }
}
