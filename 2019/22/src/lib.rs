use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Context, Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        shuffle(input, 10007, 1)?
            .into_iter()
            .position(|card| card == 2019)
            .context("Cannot find card 2019")
    }

    pub(super) fn part_2(input: &str) -> Result<i128> {
        // See https://www.reddit.com/r/adventofcode/comments/ee0rqi/2019_day_22_solutions.
        //
        // We can treat each technique as a
        // [linear function](https://en.wikipedia.org/wiki/Linear_function_(calculus)) modulo M,
        // where M is the size of the deck:
        // - deal into new stack: f(x) = M - 1 - x === -x - 1 (mod M);
        // - cut n: f(x) = x - n (mod M);
        // - deal with increment n: f(x) = nx (mod M).
        //
        // Since the function itself, and the result of applying a function on top of another
        // function is always of the form ax + b, we simply track (a, b) for calculations here.
        //
        // Note that ax + b (mod M) === (ax (mod M) + b (mod M)) (mod M).
        //
        // If S = single shuffle, then we are looking for S ^ 101741582076661 for the full shuffle.
        //
        // Finally, the puzzle is looking for the card at the 2020th position, i.e.
        // card at position n: f(x) = ax + b === n            (mod M)
        //                     =>         ax === n - b        (mod M)
        //                     =>          x === a^-1 (n - b) (mod M)

        const DECK_SIZE: i128 = 119315717514047;
        const CYCLES: i128 = 101741582076661;
        let apply = const_apply::<DECK_SIZE>;
        let inverse = const_inverse::<DECK_SIZE>;

        let techniques = input
            .lines()
            .map(str::parse::<Technique>)
            .collect::<Result<Vec<_>>>()?;

        let single_shuffle =
            techniques
                .into_iter()
                .fold((1, 0), |acc, technique| match technique {
                    Technique::DealIntoNewStack => apply((-1, -1), acc),
                    Technique::Cut(n) => apply((1, -n as i128), acc),
                    Technique::DealWithIncrement(n) => apply((n as i128, 0), acc),
                });

        let Some(highest_one) = CYCLES.highest_one() else {
            bail!("Cannot retrieve index of highest one from CYCLES");
        };

        let mut s_i = single_shuffle;
        let mut acc = (1, 0);

        for i in 0..=highest_one {
            if (1 << i) & CYCLES == (1 << i) {
                acc = apply(s_i, acc);
            }

            s_i = apply(s_i, s_i);
        }

        inverse(acc, 2020)
    }

    type Params = (i128, i128);

    fn const_apply<const N: i128>(g: Params, f: Params) -> Params {
        let (a, b) = f;
        let (c, d) = g;

        ((c * a).rem_euclid(N), (c * b + d).rem_euclid(N))
    }

    fn const_inverse<const N: i128>(params: Params, x: i128) -> Result<i128> {
        let i = modular_inverse(params.0, N).context("Cannot find modular inverse")?;

        Ok((i * (x - params.1)).rem_euclid(N))
    }

    /// Finds the inverse of ax === 1 (mod n).
    fn modular_inverse(a: i128, n: i128) -> Option<i128> {
        // See https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm.

        if n <= 1 {
            return None;
        }

        let a = a.rem_euclid(n);
        if a == 0 {
            return None;
        }

        let mut t = 0;
        let mut next_t = 1;
        let mut r = n;
        let mut next_r = a;

        while next_r != 0 {
            let quotient = r / next_r;

            (t, next_t) = (next_t, t - quotient * next_t);
            (r, next_r) = (next_r, r - quotient * next_r)
        }

        if r > 1 {
            None
        } else if t < 0 {
            Some(t + n)
        } else {
            Some(t)
        }
    }

    enum Technique {
        DealIntoNewStack,
        Cut(isize),
        DealWithIncrement(usize),
    }

    impl std::str::FromStr for Technique {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if s == "deal into new stack" {
                Ok(Self::DealIntoNewStack)
            } else if let Some(n) = s.strip_prefix("cut ") {
                let n = n.parse()?;

                Ok(Self::Cut(n))
            } else if let Some(n) = s.strip_prefix("deal with increment ") {
                let n = n.parse()?;

                Ok(Self::DealWithIncrement(n))
            } else {
                Err(anyhow!("Invalid technique: {}", s))
            }
        }
    }

    fn shuffle(techniques: &str, deck_size: u64, cycles: usize) -> Result<Vec<u64>> {
        let techniques = techniques
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        let mut deck = (0..deck_size).collect::<Vec<_>>();

        for _ in 0..cycles {
            for technique in &techniques {
                deck = match technique {
                    Technique::DealIntoNewStack => deal_into_new_stack(deck),
                    Technique::Cut(n) => cut_n(deck, *n),
                    Technique::DealWithIncrement(n) => deal_with_increment_n(deck, *n),
                };
            }
        }

        Ok(deck)
    }

    fn deal_into_new_stack(mut deck: Vec<u64>) -> Vec<u64> {
        let len = deck.len();

        for index in 0..len / 2 {
            deck.swap(index, len - 1 - index);
        }

        deck
    }

    fn cut_n(mut deck: Vec<u64>, n: isize) -> Vec<u64> {
        let len = deck.len();

        if n < 0 {
            deck.rotate_right(n.unsigned_abs() % len);
        } else {
            deck.rotate_left(n.unsigned_abs() % len);
        }

        deck
    }

    fn deal_with_increment_n(deck: Vec<u64>, n: usize) -> Vec<u64> {
        let len = deck.len();

        let mut new_order = (0..len)
            .map(|index| (index * n) % len)
            .zip(deck)
            .collect::<Vec<_>>();
        new_order.sort_unstable_by_key(|(index, _)| *index);

        new_order.into_iter().unzip::<_, _, Vec<_>, Vec<_>>().1
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"deal with increment 7
deal into new stack
deal into new stack";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [0, 3, 6, 9, 2, 5, 8, 1, 4, 7]
            );
        }

        #[test]
        fn example_1_b() {
            let input = r"cut 6
deal with increment 7
deal into new stack";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [3, 0, 7, 4, 1, 8, 5, 2, 9, 6]
            );
        }

        #[test]
        fn example_1_c() {
            let input = r"deal with increment 7
deal with increment 9
cut -2";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [6, 3, 0, 7, 4, 1, 8, 5, 2, 9]
            );
        }

        #[test]
        fn example_1_d() {
            let input = r"deal into new stack
cut -2
deal with increment 7
cut 8
cut -4
deal with increment 7
cut 3
deal with increment 9
deal with increment 3
cut -1";

            assert_eq!(
                shuffle(input, 10, 1).unwrap(),
                [9, 2, 5, 8, 1, 4, 7, 0, 3, 6]
            );
        }

        #[test]
        fn test_1_a() {
            assert_eq!(
                deal_into_new_stack(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
                [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
            );
        }

        #[test]
        fn test_1_b() {
            assert_eq!(
                cut_n(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 3),
                [3, 4, 5, 6, 7, 8, 9, 0, 1, 2]
            );
            assert_eq!(
                cut_n(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], -4),
                [6, 7, 8, 9, 0, 1, 2, 3, 4, 5]
            );
        }

        #[test]
        fn test_1_c() {
            assert_eq!(
                deal_with_increment_n(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 3),
                [0, 7, 4, 1, 8, 5, 2, 9, 6, 3]
            );
        }
    }
}
