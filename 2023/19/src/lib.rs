use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashMap, range::RangeInclusive, str::FromStr};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (workflows, parts) = parse_input_into_workflows_and_parts(input)?;

        Ok(parts
            .into_iter()
            .filter(|part| is_accepted(part, "in", &workflows))
            .map(|part| part.0.into_iter().sum::<u32>())
            .sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        // For each rule in a workflow, consume the range that fits the comparison, and leave the
        // complementary range to the next rule in line.

        let (workflows, _) = parse_input_into_workflows_and_parts(input)?;

        Ok(
            accepted_part_ranges(Some(Default::default()), "in", &workflows)
                .iter()
                .map(PartRanges::combinations)
                .sum(),
        )
    }

    #[repr(usize)]
    #[derive(Clone, Copy)]
    enum Category {
        X = 0,
        M,
        A,
        S,
    }

    impl FromStr for Category {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "x" => Ok(Self::X),
                "m" => Ok(Self::M),
                "a" => Ok(Self::A),
                "s" => Ok(Self::S),
                _ => Err(anyhow!("Invalid category: {}", s)),
            }
        }
    }

    /// [x, m, a, s]
    struct Part([u32; 4]);

    impl FromStr for Part {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((x, m_a_s)) = s
                .strip_prefix("{x=")
                .and_then(|s| s.strip_suffix('}'))
                .and_then(|s| s.split_once(",m="))
            else {
                bail!("Cannot split input into x and m, a, s: {}", s);
            };

            let Some((m, a_s)) = m_a_s.split_once(",a=") else {
                bail!("Cannot split input into m and a, s: {}", m_a_s);
            };

            let Some((a, s)) = a_s.split_once(",s=") else {
                bail!("Cannot split input into a and s: {}", a_s);
            };

            let x = x.parse()?;
            let m = m.parse()?;
            let a = a.parse()?;
            let s = s.parse()?;

            Ok(Self([x, m, a, s]))
        }
    }

    impl Part {
        fn get(&self, category: Category) -> u32 {
            self.0[category as usize]
        }
    }

    enum Comparison {
        LessThan,
        GreaterThan,
    }

    impl FromStr for Comparison {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            match s {
                "<" => Ok(Self::LessThan),
                ">" => Ok(Self::GreaterThan),
                _ => Err(anyhow!("Invalid comparison: {}", s)),
            }
        }
    }

    impl Comparison {
        fn evaluate(&self, value: u32, threshold: u32) -> bool {
            match self {
                Self::LessThan => value < threshold,
                Self::GreaterThan => value > threshold,
            }
        }

        /// Applies the [Comparison] to the given range.
        ///
        /// Returns the subranges (from `range`) that evaluates to true and false.
        fn evaluate_range(
            &self,
            range: RangeInclusive<u32>,
            threshold: u32,
        ) -> (Option<RangeInclusive<u32>>, Option<RangeInclusive<u32>>) {
            match (
                self,
                range.start.cmp(&threshold),
                range.last.cmp(&threshold),
            ) {
                (Self::LessThan, Ordering::Less, Ordering::Less)
                | (Self::GreaterThan, Ordering::Greater, Ordering::Greater) => (Some(range), None),
                (Self::LessThan, Ordering::Less, Ordering::Equal) => (
                    Some((range.start..=range.last - 1).into()),
                    Some((range.last..=range.last).into()),
                ),
                (Self::GreaterThan, Ordering::Equal, Ordering::Greater) => (
                    Some((range.start + 1..=range.last).into()),
                    Some((range.start..=range.start).into()),
                ),
                (Self::LessThan, Ordering::Less, Ordering::Greater) => (
                    Some((range.start..=threshold - 1).into()),
                    Some((threshold..=range.last).into()),
                ),
                (Self::GreaterThan, Ordering::Less, Ordering::Greater) => (
                    Some((threshold + 1..=range.last).into()),
                    Some((range.start..=threshold).into()),
                ),
                (Self::LessThan, Ordering::Equal, Ordering::Equal)
                | (Self::LessThan, Ordering::Equal, Ordering::Greater)
                | (Self::LessThan, Ordering::Greater, Ordering::Greater)
                | (Self::GreaterThan, Ordering::Less, Ordering::Less)
                | (Self::GreaterThan, Ordering::Less, Ordering::Equal)
                | (Self::GreaterThan, Ordering::Equal, Ordering::Equal) => (None, Some(range)),
                _ => unreachable!(),
            }
        }
    }

    struct Condition {
        category: Category,
        comparison: Comparison,
        threshold: u32,
    }

    impl FromStr for Condition {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Input is not ASCII");
            }

            let Some(comparison) = s.find(['<', '>']) else {
                bail!("Cannot find position of comparison: {}", s);
            };

            let category = s[..comparison].parse()?;
            let threshold = s[comparison + 1..].parse()?;

            let comparison = s[comparison..comparison + 1].parse()?;

            Ok(Self {
                category,
                comparison,
                threshold,
            })
        }
    }

    impl Condition {
        fn evaluate(&self, part: &Part) -> bool {
            self.comparison
                .evaluate(part.get(self.category), self.threshold)
        }

        /// Applies the [Condition] on the given [PartRanges].
        ///
        /// Returns the sub-[PartRanges] that evaluates to true and false.
        fn evaluate_part_ranges(
            &self,
            part_ranges: PartRanges,
        ) -> (Option<PartRanges>, Option<PartRanges>) {
            let (success_part_ranges, failure_part_ranges) = self
                .comparison
                .evaluate_range(part_ranges.get(self.category), self.threshold);

            let success_part_ranges =
                success_part_ranges.map(|range| part_ranges.set(self.category, range));

            let failure_part_ranges =
                failure_part_ranges.map(|range| part_ranges.set(self.category, range));

            (success_part_ranges, failure_part_ranges)
        }
    }

    enum Rule<'a> {
        Accept,
        Reject,
        Redirect(&'a str),
        Conditional(Condition, Box<Rule<'a>>),
    }

    impl<'a> TryFrom<&'a str> for Rule<'a> {
        type Error = anyhow::Error;

        fn try_from(value: &'a str) -> std::result::Result<Self, Self::Error> {
            match value {
                "A" => Ok(Self::Accept),
                "R" => Ok(Self::Reject),
                s if !s.contains(':') => Ok(Self::Redirect(s)),
                _ => {
                    let Some((condition, rule)) = value.split_once(':') else {
                        bail!("Cannot split input into condition and rule: {}", value);
                    };

                    let condition = condition.parse()?;

                    let rule = rule.try_into()?;

                    Ok(Self::Conditional(condition, Box::new(rule)))
                }
            }
        }
    }

    impl Rule<'_> {
        /// Applies the [Rule] to the given [Part].
        ///
        /// If the [Rule] evaluates to true, reduces itself to one of [Rule::Accept], [Rule::Reject]
        /// or [Rule::Redirect]. Returns None if [Rule] evaluate to false.
        fn apply(&self, part: &Part) -> Option<&Rule<'_>> {
            match self {
                Self::Conditional(condition, rule) if condition.evaluate(part) => Some(rule),
                Self::Conditional(_, _) => None,
                _ => Some(self),
            }
        }

        /// Applies the [Rule] to the given [PartRanges].
        ///
        /// Returns the reduced [Rule] (see [Rule::apply]) and the sub-[PartRanges] that evaluates
        /// to true and false.
        fn apply_to_part_ranges(
            &self,
            part_ranges: PartRanges,
        ) -> (&Rule<'_>, (Option<PartRanges>, Option<PartRanges>)) {
            match self {
                Self::Conditional(condition, rule) => {
                    (rule, condition.evaluate_part_ranges(part_ranges))
                }
                _ => (self, (Some(part_ranges), None)),
            }
        }
    }

    type Workflow<'a> = Vec<Rule<'a>>;

    fn parse_input_into_workflows_and_parts(
        input: &str,
    ) -> Result<(HashMap<&str, Workflow<'_>>, Vec<Part>)> {
        let Some((workflows, parts)) = input.split_once("\n\n") else {
            bail!("Cannot split input into workflows and parts: {}", input);
        };

        let workflows = workflows
            .lines()
            .map(parse_workflow)
            .collect::<Result<HashMap<_, _>>>()?;

        let parts = parts.lines().map(str::parse).collect::<Result<Vec<_>>>()?;

        Ok((workflows, parts))
    }

    fn parse_workflow(input: &'_ str) -> Result<(&'_ str, Workflow<'_>)> {
        let Some((name, rules)) = input.strip_suffix('}').and_then(|s| s.split_once('{')) else {
            bail!("Cannot split input into name and rules: {}", input);
        };

        let rules = rules
            .split_terminator(',')
            .map(Rule::try_from)
            .collect::<Result<Vec<_>>>()?;

        Ok((name, rules))
    }

    fn is_accepted(part: &Part, workflow: &str, workflows: &HashMap<&str, Workflow>) -> bool {
        let Some(workflow) = workflows.get(workflow) else {
            unreachable!("Cannot get workflow: {}", workflow);
        };

        match workflow.iter().find_map(|rule| rule.apply(part)) {
            Some(Rule::Accept) => true,
            Some(Rule::Redirect(workflow)) => is_accepted(part, workflow, workflows),
            _ => false,
        }
    }

    fn accepted_part_ranges(
        part_ranges: Option<PartRanges>,
        workflow: &str,
        workflows: &HashMap<&str, Workflow>,
    ) -> Vec<PartRanges> {
        if part_ranges.is_none() {
            return Vec::new();
        }

        let Some(workflow) = workflows.get(workflow) else {
            unreachable!("Cannot get workflow: {}", workflow);
        };

        let mut remaining_part_ranges = part_ranges;
        let mut output = Vec::new();

        for rule in workflow {
            if let Some(part_ranges) = remaining_part_ranges {
                match rule.apply_to_part_ranges(part_ranges) {
                    (Rule::Accept, (success_ranges, failure_ranges)) => {
                        if let Some(success_ranges) = success_ranges {
                            output.push(success_ranges);
                        }

                        remaining_part_ranges = failure_ranges;
                    }
                    (Rule::Reject, (_, failure_ranges)) => {
                        remaining_part_ranges = failure_ranges;
                    }
                    (Rule::Redirect(workflow), (success_ranges, failure_ranges)) => {
                        output.extend(accepted_part_ranges(success_ranges, workflow, workflows));

                        remaining_part_ranges = failure_ranges;
                    }
                    _ => unreachable!(),
                }
            }
        }

        output
    }

    /// [x_range, m_range, a_range, s_range]
    #[derive(Clone, Copy)]
    struct PartRanges([RangeInclusive<u32>; 4]);

    impl Default for PartRanges {
        fn default() -> Self {
            Self([(1..=4000).into(); 4])
        }
    }

    impl PartRanges {
        fn get(&self, category: Category) -> RangeInclusive<u32> {
            self.0[category as usize]
        }

        /// Gets a copy of the [PartRanges], replacing the range in the given [Category].
        fn set(&self, category: Category, range: RangeInclusive<u32>) -> Self {
            let mut new = *self;

            new.0[category as usize] = range;

            new
        }

        /// Counts the number of combinations in this [PartRanges].
        fn combinations(&self) -> u64 {
            self.0
                .iter()
                .map(|range| {
                    assert!(range.start <= range.last);

                    (range.last - range.start + 1) as u64
                })
                .product()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 19114);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 167409079868000);
        }
    }
}
