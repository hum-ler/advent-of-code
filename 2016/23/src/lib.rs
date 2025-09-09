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

    use aoc_2016_assembunny::{Computer, REGISTER_A};

    pub(super) fn part_1(input: &str) -> Result<i32> {
        let mut computer = input.parse::<Computer>()?;
        computer.registers[REGISTER_A] = 7;

        computer.run();

        Ok(computer.registers[REGISTER_A])
    }

    pub(super) fn part_2(input: &str) -> Result<i32> {
        // Even in debug mode, we can get the result in under one min. However, let's rewrite the
        // input to use multiplication instead.
        let input = rewrite_input(input);

        let mut computer = input.parse::<Computer>()?;
        computer.registers[REGISTER_A] = 12;

        computer.run();

        Ok(computer.registers[REGISTER_A])
    }

    fn rewrite_input(_input: &str) -> &'static str {
        // Looking at the input:
        // 1. Lines 1 to 5 sets up the registers:
        //    - a = init_value;
        //    - b = a - 1 = init_value - 1;
        //    - c = b = init_value - 1;
        //    - d = a = init_value.
        // 2. Lines 6 to 10: a = c * d
        // 3. Lines 11 to 16 updates a 2nd multiplication loop:
        //    - b = b - 1;
        //    - c = 2 * b;
        //    - d = a (from line 3).
        // 4. Line 17: this tgl depends on c:
        //    - first iteration is ((init_value - 1) - 1) * 2 = 20;
        //    - always an even number, decreases by 2 each iteration (because of line 11).
        //    If we look at all the odd instructions after 17:
        //    - the jnz at 19 and 21 convert to cpy;
        //    - the inc at 23 and 25 convert to dec (creating another multiplication loop);
        //    - of particular importance, the conversion of line 19 breaks the loop that would
        //      otherwise bring us all the way back to line 2. This occurs when c = 2 or b = 1.
        // 5. Line 19: a = a * b
        // 6. Line 18 to 21 (after tgl):
        //    - c = 93;
        //    - d = 80.
        // 7. Line 22 to 26 (after tgl): a = a + c * d
        //
        // Effectively, this is the pseudocode for the program:
        //   a = 12;
        //   for b in 1..=a - 1 {
        //      a *= b;
        //   }
        //   a + 93 * 80

        r"cpy a b
dec b
cpy b c
dec c
mul a b a
jnz c -4
mul 80 93 c
inc a
dec c
jnz c -2"
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            // The first instruction will overwrite the 7 in register a.
            let input = r"cpy 2 a
tgl a
tgl a
tgl a
cpy 1 a
dec a
dec a";

            assert_eq!(part_1(input).unwrap(), 3);
        }
    }
}
