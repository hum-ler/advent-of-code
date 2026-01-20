use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        input
            .lines()
            .filter_map(|line| {
                syntax_error(line).and_then(|error| match error {
                    SyntaxError::IllegalChar(ch) => Some(illegal_char_score(ch)),
                    SyntaxError::Incomplete(_) => None,
                })
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let mut completion_seq_scores = input
            .lines()
            .filter_map(|line| {
                syntax_error(line).and_then(|error| match error {
                    SyntaxError::IllegalChar(_) => None,
                    SyntaxError::Incomplete(v) => Some(completion_seq_score(&v)),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        if completion_seq_scores.len() & 1 != 1 {
            bail!("Num of incomplete seqs is not odd");
        }

        completion_seq_scores.sort_unstable();

        completion_seq_scores
            .get(completion_seq_scores.len() / 2)
            .copied()
            .ok_or_else(|| anyhow!("Cannot retrieve middle score"))
    }

    /// The type of syntax error caught.
    enum SyntaxError {
        /// Illegal char is present in the seq.
        ///
        /// Embeds the first illegal char encountered.
        IllegalChar(char),

        /// Seq is incomplete.
        ///
        /// Embeds the stack of opening chars when the seq ended prematurely.
        Incomplete(Vec<char>),
    }

    fn syntax_error(line: &str) -> Option<SyntaxError> {
        let mut stack = Vec::new();

        for ch in line.chars() {
            match ch {
                '(' | '[' | '{' | '<' => stack.push(ch),

                ')' => {
                    let Some('(') = stack.pop() else {
                        return Some(SyntaxError::IllegalChar(')'));
                    };
                }
                ']' => {
                    let Some('[') = stack.pop() else {
                        return Some(SyntaxError::IllegalChar(']'));
                    };
                }
                '}' => {
                    let Some('{') = stack.pop() else {
                        return Some(SyntaxError::IllegalChar('}'));
                    };
                }
                '>' => {
                    let Some('<') = stack.pop() else {
                        return Some(SyntaxError::IllegalChar('>'));
                    };
                }

                // Consider all other chars as illegal.
                _ => return Some(SyntaxError::IllegalChar(ch)),
            }
        }

        (!stack.is_empty()).then_some(SyntaxError::Incomplete(stack))
    }

    fn illegal_char_score(illegal_char: char) -> Result<u32> {
        match illegal_char {
            ')' => Ok(3),
            ']' => Ok(57),
            '}' => Ok(1197),
            '>' => Ok(25137),
            _ => Err(anyhow!("Non-scoring illegal char: {}", illegal_char)),
        }
    }

    fn completion_seq_score(opening_chars_stack: &[char]) -> Result<u64> {
        opening_chars_stack
            .iter()
            .rev()
            .try_fold(0, |acc, ch| match ch {
                '(' => Ok(acc * 5 + 1),
                '[' => Ok(acc * 5 + 2),
                '{' => Ok(acc * 5 + 3),
                '<' => Ok(acc * 5 + 4),
                _ => Err(anyhow!("Invalid opening char: {}", ch)),
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"[({(<(())[]>[[{[]{<()<>>
[(()[<>])]({[<{<<[]>>(
{([(<{}[<>[]}>{[]{[(<()>
(((({<>}<{<{<>}{[]{[]{}
[[<[([]))<([[{}[[()]]]
[{[{({}]{}}([{[{{{}}([]
{<[[]]>}<{[{[{[]{()[[[]
[<(<(<(<{}))><([]([]()
<{([([[(<>()){}]>(<<{{
<{([{{}}[<[[[<>{}]]]>[]]";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 26397);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 288957);
        }
    }
}
