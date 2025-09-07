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

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (medicine, replacements) = parse_input_into_medicine_and_replacements(input)?;

        let mut created_molecules = HashSet::new();
        for search_term in replacements.keys() {
            for (index, _) in medicine.match_indices(search_term) {
                for replacement_term in &replacements[search_term] {
                    let mut created_molecule = String::from(medicine);

                    // search_term must be ASCII otherwise str::len will not work.
                    created_molecule
                        .replace_range(index..index + search_term.len(), replacement_term);

                    created_molecules.insert(created_molecule);
                }
            }
        }

        Ok(created_molecules.len())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        // The problem can be rephrased as: how many steps does it take to reduce the medicine
        // molecule down to just "e"?
        //
        // A naive search for the shortest path doesn't work in reasonable time.
        //
        // Looking at the input:
        // 1. There is no direct replacement for "Ar", "C", "Rn", "Y".
        // 2. "Ar" and "Rn" always come as a pair, behind one other element. "Y" is always in
        //    between "Ar" and "Rn", sandwiched by other single elements:
        //   - A, "Rn", S, "Ar" => B
        //   - A, "Rn", S1, "Y", S2, "Ar" => B
        //   - A, "Rn", S1, "Y", S2, "Y", S3, "Ar" => B
        // 3. Other substitutions always reduce from 2 elements to 1 element (including to "e"):
        //   - A1, A2 => B
        //
        // If we just look at 3., it takes n - 1 steps to reduce n elements to a single element.
        //
        // Now consider 2., it takes n - 1 steps to reduce n elements to S. Same thing applies for
        // S1, S2, and S3. After that, it takes 1 more step to reduce any of the cases to a single
        // element.
        //
        // We can count this without doing any actual substitution.
        //
        // The examples differ from the input in that, from the examples, "e" comes from 1 element,
        // whereas in the input, "e" always comes from 2 elements. So, when counting for the
        // examples, we need to add 1 more step.

        let (medicine, _) = parse_input_into_medicine_and_replacements(input)?;

        count_steps(split_elements(medicine))
    }

    /// search_term -> [replacement_term]
    type Replacements<'a> = HashMap<&'a str, Vec<&'a str>>;

    fn parse_input_into_medicine_and_replacements(
        input: &'_ str,
    ) -> Result<(&'_ str, Replacements<'_>)> {
        let Some((terms, molecule)) = input.split_once("\n\n") else {
            bail!(
                "Cannot split input into replacements and molecule: {}",
                input
            );
        };

        let mut replacements = Replacements::new();
        for line in terms.lines() {
            let Some((search_term, replacement_term)) = line.split_once(" => ") else {
                bail!(
                    "Cannot split input into search and replacement terms: {}",
                    line
                );
            };

            let entry = replacements.entry(search_term).or_default();
            entry.push(replacement_term);
        }

        Ok((molecule, replacements))
    }

    /// Encapsulates an element in a molecule so that the number of chars does not matter.
    struct Element<'a>(&'a str);

    /// Splits a molecule into a sequence of [Element]s.
    fn split_elements(molecule: &'_ str) -> impl Iterator<Item = Element<'_>> {
        let mut elements = Vec::new();

        let mut iter = molecule.char_indices().peekable();
        while let Some((index, ch)) = iter.next() {
            if ch.is_ascii_uppercase() {
                if let Some((next_index, next_ch)) = iter.peek()
                    && next_ch.is_ascii_lowercase()
                {
                    elements.push(Element(&molecule[index..=*next_index]));
                } else {
                    elements.push(Element(&molecule[index..=index]));
                }
            }
        }

        elements.into_iter()
    }

    /// Counts the number of steps required to reduce a sequence of [Element]s into a single one.
    fn count_steps<'a>(iter: impl IntoIterator<Item = Element<'a>>) -> Result<usize> {
        let steps = iter.into_iter().try_fold(0, |acc, element| match element {
            // Each (X, "Rn", ..., "Ar") group takes 2 steps to reduce. Since X is already counted,
            // we just add 1 here. You could also think of it as: count (X, "Rn", ..., "Ar") as a
            // single element, but add 1 more step to remove the ("Rn", ..., "Ar") part entirely.
            Element("Rn") => Ok(acc + 1),

            // After "Rn", each group of n elements before "Y" or "Ar" takes n - 1 steps to reduce.
            Element("Y") | Element("Ar") => {
                if acc > 0 {
                    Ok(acc - 1)
                } else {
                    Err(anyhow!("Integer underflow when counting steps"))
                }
            }

            _ => Ok(acc + 1),
        })?;

        // n elements take n - 1 steps.
        if steps < 2 {
            bail!("Sequence is too short");
        }

        Ok(steps - 1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"H => HO
H => OH
O => HH

HOH";

            assert_eq!(part_1(input).unwrap(), 4);
        }

        #[test]
        fn example_1_b() {
            let input = r"H => HO
H => OH
O => HH

HOHOHO";

            assert_eq!(part_1(input).unwrap(), 7);
        }

        #[test]
        fn example_2_a() {
            let input = r"e => H
e => O
H => HO
H => OH
O => HH

HOH";

            assert_eq!(part_2(input).unwrap() + 1, 3);
        }

        #[test]
        fn example_2_b() {
            let input = r"e => H
e => O
H => HO
H => OH
O => HH

HOHOHO";

            assert_eq!(part_2(input).unwrap() + 1, 6);
        }

        #[test]
        fn test_2() {
            assert!(count_steps(split_elements("")).is_err());
            assert!(count_steps(split_elements("H")).is_err());
            assert_eq!(count_steps(split_elements("HO")).unwrap(), 1);
            assert_eq!(count_steps(split_elements("HOHOHO")).unwrap(), 5);
            assert_eq!(count_steps(split_elements("XXRnXAr")).unwrap(), 2);
            assert_eq!(count_steps(split_elements("XXRnXXXArXX")).unwrap(), 6);
            assert_eq!(count_steps(split_elements("XXRnXYXAr")).unwrap(), 2);
            assert_eq!(count_steps(split_elements("XRnXXXYXXXYXXXArX")).unwrap(), 8);
        }
    }
}
