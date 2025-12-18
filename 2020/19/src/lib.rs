use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (rules, messages) = parse_input_into_rules_and_messages(input)?;

        Ok(messages
            .iter()
            .filter(|message| is_rule_0_match(message, &rules))
            .count())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // Since 0: 8 11, and now:
        //  (i) 8: 42 | 42 8
        // (ii) 11: 42 31 | 42 11 31
        //
        //  (i) 8 must resolve into x 42s, where x >= 1.
        // (ii) 11 must resolve into y 42s followed by y 31s, where y >= 1.
        //
        //   => 0 must resolve into n 42s followed by m 31s, where n > m, m >= 1.

        let (rules, messages) = parse_input_into_rules_and_messages(input)?;

        Ok(messages
            .iter()
            .filter(|message| is_modified_rule_0_match(message, &rules))
            .count())
    }

    type RuleId = u8;

    enum Rule<'a> {
        Literal(&'a str),
        Seq(Vec<RuleId>),
        Either(Vec<RuleId>, Vec<RuleId>),
    }

    impl<'a> TryFrom<&'a str> for Rule<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            if value.starts_with('"') {
                let Some(literal) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                else {
                    bail!("Cannot extract literal from input: {}", value);
                };

                Ok(Self::Literal(literal))
            } else if value.contains('|') {
                let Some((left, right)) = value.split_once('|') else {
                    bail!("Cannot split input into left and right: {}", value);
                };

                let left = left
                    .split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;
                let right = right
                    .split_ascii_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;

                Ok(Self::Either(left, right))
            } else {
                let seq = value
                    .split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;

                Ok(Self::Seq(seq))
            }
        }
    }

    type Rules<'a> = HashMap<RuleId, Rule<'a>>;

    fn parse_input_into_rules_and_messages(input: &'_ str) -> Result<(Rules<'_>, Vec<&str>)> {
        if !input.is_ascii() {
            bail!("Input is not ASCII, so len comparisons will be invalid");
        }

        let Some((rules, messages)) = input.split_once("\n\n") else {
            bail!("Cannot split input into rules and messages: {}", input);
        };

        let rules = rules
            .lines()
            .map(|line| {
                let Some((id, rule)) = line.split_once(": ") else {
                    bail!("Cannot split input into ID and rule: {}", line);
                };

                let id = id.parse()?;
                let rule = rule.try_into()?;

                Ok((id, rule))
            })
            .collect::<Result<_>>()?;

        let messages = messages.lines().collect();

        Ok((rules, messages))
    }

    /// Tries to match the start of the message to the given rule.
    ///
    /// Returns the len of the matching substring if it succeeds. Otherwise, returns None.
    fn rule_match(rule_id: &RuleId, message: &str, rules: &Rules) -> Option<usize> {
        if message.is_empty() {
            return None;
        }

        match rules.get(rule_id)? {
            Rule::Literal(literal) => message.starts_with(literal).then_some(literal.len()),
            Rule::Seq(seq) => seq_match(seq, message, rules),
            Rule::Either(left, right) => {
                seq_match(left, message, rules).or(seq_match(right, message, rules))
            }
        }
    }

    /// Tries to match the start of the message to the given seq of rules.
    ///
    /// Returns the len of the matching substring of the entire seq if it succeeds. Otherwise,
    /// returns None.
    fn seq_match(seq: &[RuleId], message: &str, rules: &Rules) -> Option<usize> {
        let mut offset = 0;

        for rule_id in seq {
            offset += rule_match(rule_id, &message[offset..], rules)?;
        }

        Some(offset)
    }

    /// Checks whether the message matches rule 0 exactly.
    fn is_rule_0_match(message: &str, rules: &Rules) -> bool {
        rule_match(&0, message, rules).is_some_and(|offset| offset == message.len())
    }

    /// Checks whether the message matches rule 0 exactly.
    ///
    /// The rules for 8 and 11 are modified according to the puzzle instructions.
    fn is_modified_rule_0_match(message: &str, rules: &Rules) -> bool {
        let mut offset = 0;
        let mut n = 0;
        let mut m = 0;

        while let Some(partial_offset) = rule_match(&42, &message[offset..], rules) {
            offset += partial_offset;
            n += 1;
        }

        while let Some(partial_offset) = rule_match(&31, &message[offset..], rules) {
            offset += partial_offset;
            m += 1;
        }

        offset == message.len() && n > m && m >= 1
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r#"0: 4 1 5
1: 2 3 | 3 2
2: 4 4 | 5 5
3: 4 5 | 5 4
4: "a"
5: "b"

ababbb
bababa
abbbab
aaabbb
aaaabbb"#;

            assert_eq!(part_1(input).unwrap(), 2);
        }

        #[test]
        fn example_2() {
            let input = r#"42: 9 14 | 10 1
9: 14 27 | 1 26
10: 23 14 | 28 1
1: "a"
11: 42 31
5: 1 14 | 15 1
19: 14 1 | 14 14
12: 24 14 | 19 1
16: 15 1 | 14 14
31: 14 17 | 1 13
6: 14 14 | 1 14
2: 1 24 | 14 4
0: 8 11
13: 14 3 | 1 12
15: 1 | 14
17: 14 2 | 1 7
23: 25 1 | 22 14
28: 16 1
4: 1 1
20: 14 14 | 1 15
3: 5 14 | 16 1
27: 1 6 | 14 18
14: "b"
21: 14 1 | 1 14
25: 1 1 | 1 14
22: 14 14
8: 42
26: 14 22 | 1 20
18: 15 15
7: 14 5 | 1 21
24: 14 1

abbbbbabbbaaaababbaabbbbabababbbabbbbbbabaaaa
bbabbbbaabaabba
babbbbaabbbbbabbbbbbaabaaabaaa
aaabbbbbbaaaabaababaabababbabaaabbababababaaa
bbbbbbbaaaabbbbaaabbabaaa
bbbababbbbaaaaaaaabbababaaababaabab
ababaaaaaabaaab
ababaaaaabbbaba
baabbaaaabbaaaababbaababb
abbbbabbbbaaaababbbbbbaaaababb
aaaaabbaabaaaaababaa
aaaabbaaaabbaaa
aaaabbaabbaaaaaaabbbabbbaaabbaabaaa
babaaabbbaaabaababbaabababaaab
aabbbbbaabbbaaaaaabbbbbababaaaaabbaaabba"#;

            assert_eq!(part_1(input).unwrap(), 3);
            assert_eq!(part_2(input).unwrap(), 12);
        }
    }
}
