use std::{collections::HashMap, iter, sync::LazyLock};

use anyhow::{Result, bail};

// As per the discussion at
// https://www.reddit.com/r/adventofcode/comments/1hj2odw/2024_day_21_solutions/, the trick is to
// prioritise:
//   i. same button repeats
//  ii. '<'
// iii. '^' or 'v'
//  iv. '>'

/// {(from_button, to_button) => seq}
static NUMERIC_TO_DIRECTIONAL_CONV: LazyLock<HashMap<(char, char), &str>> = LazyLock::new(|| {
    HashMap::from([
        // 7 8 9
        // 4 5 6
        // 1 2 3
        //   0 A
        (('0', '0'), "A"),
        (('0', '1'), "^<A"),
        (('0', '2'), "^A"),
        (('0', '3'), "^>A"),
        (('0', '4'), "^^<A"),
        (('0', '5'), "^^A"),
        (('0', '6'), "^^>A"),
        (('0', '7'), "^^^<A"),
        (('0', '8'), "^^^A"),
        (('0', '9'), "^^^>A"),
        (('0', 'A'), ">A"),
        (('1', '0'), ">vA"),
        (('1', '1'), "A"),
        (('1', '2'), ">A"),
        (('1', '3'), ">>A"),
        (('1', '4'), "^A"),
        (('1', '5'), "^>A"),
        (('1', '6'), "^>>A"),
        (('1', '7'), "^^A"),
        (('1', '8'), "^^>A"),
        (('1', '9'), "^^>>A"),
        (('1', 'A'), ">>vA"),
        (('2', '0'), "vA"),
        (('2', '1'), "<A"),
        (('2', '2'), "A"),
        (('2', '3'), ">A"),
        (('2', '4'), "<^A"),
        (('2', '5'), "^A"),
        (('2', '6'), "^>A"),
        (('2', '7'), "<^^A"),
        (('2', '8'), "^^A"),
        (('2', '9'), "^^>A"),
        (('2', 'A'), "v>A"),
        (('3', '0'), "<vA"),
        (('3', '1'), "<<A"),
        (('3', '2'), "<A"),
        (('3', '3'), "A"),
        (('3', '4'), "<<^A"),
        (('3', '5'), "<^A"),
        (('3', '6'), "^A"),
        (('3', '7'), "<<^^A"),
        (('3', '8'), "<^^A"),
        (('3', '9'), "^^A"),
        (('3', 'A'), "vA"),
        (('4', '0'), ">vvA"),
        (('4', '1'), "vA"),
        (('4', '2'), "v>A"),
        (('4', '3'), "v>>A"),
        (('4', '4'), "A"),
        (('4', '5'), ">A"),
        (('4', '6'), ">>A"),
        (('4', '7'), "^A"),
        (('4', '8'), "^>A"),
        (('4', '9'), "^>>A"),
        (('4', 'A'), ">>vvA"),
        (('5', '0'), "vvA"),
        (('5', '1'), "<vA"),
        (('5', '2'), "vA"),
        (('5', '3'), "v>A"),
        (('5', '4'), "<A"),
        (('5', '5'), "A"),
        (('5', '6'), ">A"),
        (('5', '7'), "<^A"),
        (('5', '8'), "^A"),
        (('5', '9'), "^>A"),
        (('5', 'A'), "vv>A"),
        (('6', '0'), "<vvA"),
        (('6', '1'), "<<vA"),
        (('6', '2'), "<vA"),
        (('6', '3'), "vA"),
        (('6', '4'), "<<A"),
        (('6', '5'), "<A"),
        (('6', '6'), "A"),
        (('6', '7'), "<<^A"),
        (('6', '8'), "<^A"),
        (('6', '9'), "^A"),
        (('6', 'A'), "vvA"),
        (('7', '0'), ">vvvA"),
        (('7', '1'), "vvA"),
        (('7', '2'), "vv>A"),
        (('7', '3'), "vv>>A"),
        (('7', '4'), "vA"),
        (('7', '5'), "v>A"),
        (('7', '6'), "v>>A"),
        (('7', '7'), "A"),
        (('7', '8'), ">A"),
        (('7', '9'), ">>A"),
        (('7', 'A'), ">>vvvA"),
        (('8', '0'), "vvvA"),
        (('8', '1'), "<vvA"),
        (('8', '2'), "vvA"),
        (('8', '3'), "vv>A"),
        (('8', '4'), "<vA"),
        (('8', '5'), "vA"),
        (('8', '6'), "v>A"),
        (('8', '7'), "<A"),
        (('8', '8'), "A"),
        (('8', '9'), ">A"),
        (('8', 'A'), "vvv>A"),
        (('9', '0'), "<vvvA"),
        (('9', '1'), "<<vvA"),
        (('9', '2'), "<vvA"),
        (('9', '3'), "vvA"),
        (('9', '4'), "<<vA"),
        (('9', '5'), "<vA"),
        (('9', '6'), "vA"),
        (('9', '7'), "<<A"),
        (('9', '8'), "<A"),
        (('9', '9'), "A"),
        (('9', 'A'), "vvvA"),
        (('A', '0'), "<A"),
        (('A', '1'), "^<<A"),
        (('A', '2'), "<^A"),
        (('A', '3'), "^A"),
        (('A', '4'), "^^<<A"),
        (('A', '5'), "<^^A"),
        (('A', '6'), "^^A"),
        (('A', '7'), "^^^<<A"),
        (('A', '8'), "<^^^A"),
        (('A', '9'), "^^^A"),
        (('A', 'A'), "A"),
    ])
});

/// {(from_button, to_button) => seq}
static DIRECTIONAL_TO_DIRECTIONAL_CONV: LazyLock<HashMap<(char, char), &str>> =
    LazyLock::new(|| {
        HashMap::from([
            //   ^ A
            // < v >
            (('^', '^'), "A"),
            (('^', '>'), "v>A"),
            (('^', 'v'), "vA"),
            (('^', '<'), "v<A"),
            (('^', 'A'), ">A"),
            (('>', '^'), "<^A"),
            (('>', '>'), "A"),
            (('>', 'v'), "<A"),
            (('>', '<'), "<<A"),
            (('>', 'A'), "^A"),
            (('v', '^'), "^A"),
            (('v', '>'), ">A"),
            (('v', 'v'), "A"),
            (('v', '<'), "<A"),
            (('v', 'A'), "^>A"),
            (('<', '^'), ">^A"),
            (('<', '>'), ">>A"),
            (('<', 'v'), ">A"),
            (('<', '<'), "A"),
            (('<', 'A'), ">>^A"),
            (('A', '^'), "<A"),
            (('A', '>'), "vA"),
            (('A', 'v'), "<vA"),
            (('A', '<'), "v<<A"),
            (('A', 'A'), "A"),
        ])
    });

/// Finds the length of the shortest sequence for the given code, including having `numeric_pads`
/// redirections.
///
/// `numeric_pads` should include all the robot- plus human-handled keypads.
pub(crate) fn shortest_seq_len(
    code: &str,
    numeric_pads: usize,
    cache: &mut HashMap<(&str, usize), usize>,
) -> Result<usize> {
    if !code.chars().all(|ch| ch == 'A' || ch.is_ascii_digit()) {
        bail!("Invalid character in code: {}", code);
    }

    if numeric_pads == 0 {
        return Ok(code.len());
    }

    iter::once('A')
        .chain(code.chars())
        .collect::<Vec<_>>()
        .array_windows()
        .map(|[from, to]| {
            let Some(seq) = NUMERIC_TO_DIRECTIONAL_CONV.get(&(*from, *to)) else {
                bail!("Cannot retrieve sequence for {} -> {}", from, to);
            };

            shortest_seq_len_helper(seq, numeric_pads - 1, cache)
        })
        .sum()
}

fn shortest_seq_len_helper<'a>(
    seq: &'a str,
    numeric_pads: usize,
    cache: &mut HashMap<(&'a str, usize), usize>,
) -> Result<usize> {
    if let Some(cached) = cache.get(&(seq, numeric_pads)) {
        return Ok(*cached);
    }

    if numeric_pads == 0 {
        return Ok(*cache.entry((seq, numeric_pads)).or_insert(seq.len()));
    }

    let seq_len = iter::once('A')
        .chain(seq.chars())
        .collect::<Vec<_>>()
        .array_windows()
        .map(|[from, to]| {
            let Some(seq) = DIRECTIONAL_TO_DIRECTIONAL_CONV.get(&(*from, *to)) else {
                bail!("Cannot retrieve sequence for {} -> {}", from, to);
            };

            shortest_seq_len_helper(seq, numeric_pads - 1, cache)
        })
        .sum::<Result<usize>>()?;

    Ok(*cache.entry((seq, numeric_pads)).or_insert(seq_len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1_a() {
        let mut cache = Default::default();

        assert_eq!(shortest_seq_len("029A", 0, &mut cache).unwrap(), 4);
        assert_eq!(shortest_seq_len("029A", 1, &mut cache).unwrap(), 12);
        assert_eq!(shortest_seq_len("029A", 2, &mut cache).unwrap(), 28);
        assert_eq!(shortest_seq_len("029A", 3, &mut cache).unwrap(), 68);
    }

    #[test]
    fn example_1_b() {
        let mut cache = Default::default();

        assert_eq!(shortest_seq_len("980A", 3, &mut cache).unwrap(), 60);
        assert_eq!(shortest_seq_len("179A", 3, &mut cache).unwrap(), 68);
        assert_eq!(shortest_seq_len("456A", 3, &mut cache).unwrap(), 64);
        assert_eq!(shortest_seq_len("379A", 3, &mut cache).unwrap(), 64);
    }
}
