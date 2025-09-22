use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::Result;

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let mut jumps = input
            .lines()
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut ip = 0;
        let mut steps = 0;
        while ip >= 0 && ip < jumps.len() as i32 {
            let next_ip = ip + jumps[ip as usize];
            jumps[ip as usize] += 1;
            ip = next_ip;

            steps += 1;
        }

        Ok(steps)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut jumps = input
            .lines()
            .map(str::parse::<i32>)
            .collect::<Result<Vec<_>, _>>()?;

        let mut ip = 0;
        let mut steps = 0;
        while ip >= 0 && ip < jumps.len() as i32 {
            let offset = jumps[ip as usize];
            let next_ip = ip + offset;
            jumps[ip as usize] = if offset >= 3 { offset - 1 } else { offset + 1 };
            ip = next_ip;

            steps += 1;
        }

        Ok(steps)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"0
3
0
1
-3";

            assert_eq!(part_1(input).unwrap(), 5);
        }

        #[test]
        fn example_2() {
            let input = r"0
3
0
1
-3";

            assert_eq!(part_2(input).unwrap(), 10);
        }
    }
}
