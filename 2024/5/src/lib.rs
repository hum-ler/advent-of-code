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

    use anyhow::{Context, Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let (rules, updates) = parse_input_into_rules_and_updates(input)?;

        updates
            .iter()
            .filter(|update| is_in_correct_order(update, &rules))
            .map(|update| update.get(update.len() / 2).map(|d| *d as u32))
            .sum::<Option<u32>>()
            .context("Cannot get middle page numbers")
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let (rules, updates) = parse_input_into_rules_and_updates(input)?;

        updates
            .iter()
            .filter(|update| !is_in_correct_order(update, &rules))
            .map(|update| fix_order(update, &rules))
            .map(|update| update.get(update.len() / 2).map(|d| *d as u32))
            .sum::<Option<u32>>()
            .context("Cannot get middle page numbers")
    }

    type PageNum = u8;
    type Rules = HashMap<PageNum, Vec<PageNum>>;
    type Update = Vec<PageNum>;

    fn parse_input_into_rules_and_updates(input: &str) -> Result<(Rules, Vec<Update>)> {
        let Some((rules_part, updates)) = input.split_once("\n\n") else {
            bail!("Cannot split input into rules and updates: {}", input);
        };

        let mut rules = Rules::default();

        rules_part.lines().try_for_each(|line| {
            let Some((before, after)) = line.split_once('|') else {
                bail!("Cannot split input into before and after: {}", line);
            };

            let before = before.parse()?;
            let after = after.parse()?;

            rules.entry(before).or_default().push(after);

            Ok(())
        })?;

        let updates = updates
            .lines()
            .map(|line| {
                line.split_terminator(',')
                    .map(str::parse::<PageNum>)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok((rules, updates))
    }

    fn is_in_correct_order(update: &Update, rules: &Rules) -> bool {
        update.iter().enumerate().all(|(index, page_num)| {
            if let Some(afters) = rules.get(page_num) {
                update[..index]
                    .iter()
                    .all(|before| !afters.contains(before))
            } else {
                true
            }
        })
    }

    fn fix_order(update: &Update, rules: &Rules) -> Update {
        let mut update = update.to_owned();

        // Skip over prior pages that have already been checked.
        let mut skip = 0;

        'outer: loop {
            let snapshot = update.clone();

            for (curr_index, page_num) in snapshot.iter().enumerate().skip(skip) {
                if let Some(afters) = rules.get(page_num) {
                    for (before_index, before_page_num) in snapshot[..curr_index].iter().enumerate()
                    {
                        if afters.contains(before_page_num) {
                            // Move the current page just in front of the violation.
                            update.remove(curr_index);
                            update.insert(before_index, *page_num);

                            // Restart the check at the moved current page.
                            skip = before_index;

                            continue 'outer;
                        }
                    }
                }
            }

            break;
        }

        update
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 143);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 123);
        }
    }
}
