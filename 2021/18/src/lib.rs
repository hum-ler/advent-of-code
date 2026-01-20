use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{iter::Sum, ops::Add, str::FromStr};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let nums = input
            .lines()
            .map(str::parse::<SnailfishNum>)
            .collect::<Result<Vec<_>>>()?;

        let sum = nums.into_iter().sum::<SnailfishNum>();

        sum.magnitude()
            .ok_or_else(|| anyhow!("Cannot calculate magnitude from sum: {:?}", sum))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let nums = input
            .lines()
            .map(str::parse::<SnailfishNum>)
            .collect::<Result<Vec<_>>>()?;

        let Some(sums) = nums
            .iter()
            .flat_map(|num| {
                nums.iter()
                    .map(|other| (num.clone() + other.clone()).magnitude())
            })
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot get all magnitudes from adding 2 nums");
        };

        sums.into_iter()
            .max()
            .ok_or_else(|| anyhow!("Cannot find max magnitude from adding 2 nums"))
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Token {
        Open,
        Close,
        Num(u32),
    }

    #[derive(Clone, Debug, PartialEq)]
    struct SnailfishNum(Vec<Token>);

    impl Add for SnailfishNum {
        type Output = Self;

        fn add(self, rhs: Self) -> Self::Output {
            if self.is_empty() {
                return rhs;
            }
            if rhs.is_empty() {
                return self;
            }

            let mut tokens = concat(self.0, rhs.0);

            reduce(&mut tokens);

            Self(tokens)
        }
    }

    impl FromStr for SnailfishNum {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let tokens = s
                .chars()
                .filter_map(|ch| match ch {
                    '[' => Some(Ok(Token::Open)),
                    ']' => Some(Ok(Token::Close)),
                    ',' => None,
                    ch if ch.is_ascii_digit() => {
                        if let Some(digit) = ch.to_digit(10) {
                            Some(Ok(Token::Num(digit)))
                        } else {
                            Some(Err(anyhow!("Cannot parse digit: {}", ch)))
                        }
                    }
                    _ => Some(Err(anyhow!("Invalid input: {}", ch))),
                })
                .collect::<Result<Vec<_>>>()?;

            Ok(Self(tokens))
        }
    }

    impl Sum for SnailfishNum {
        fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
            iter.fold(SnailfishNum(Vec::new()), |acc, num| acc + num)
        }
    }

    impl SnailfishNum {
        fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        fn magnitude(&self) -> Option<u32> {
            magnitude(&self.0)
        }
    }

    /// Combines 2 Vecs of [Token]s together by extending the first Vec with the second one, and
    /// surrounding the result with [Token::Open] and [Token::Close].
    ///
    /// Effectively, this is the same as adding 2 [SnailfishNum]s, but without the wrapping and the
    /// necessary reduction.
    fn concat(tokens: Vec<Token>, other: Vec<Token>) -> Vec<Token> {
        let mut combined = vec![Token::Open];
        combined.extend(tokens);
        combined.extend(other);
        combined.push(Token::Close);

        combined
    }

    /// Reduces the Vec of [Token]s representing a [SnailfishNum].
    fn reduce(tokens: &mut Vec<Token>) {
        loop {
            if explode(tokens) {
                continue;
            }

            if split(tokens) {
                continue;
            }

            break;
        }
    }

    /// Performs the "explode" action on the Vec of [Token]s representing a [SnailfishNum] one time
    /// (left-most occurrence).
    ///
    /// Return true if tokens has been modified. Otherwise false.
    fn explode(tokens: &mut Vec<Token>) -> bool {
        // Find the first Open with over-nesting.
        if let Some((open_pos, &Token::Open)) = {
            let mut depth = 0;

            tokens.iter().enumerate().find(|(_, token)| match token {
                Token::Open => {
                    depth += 1;

                    depth == 5
                }
                Token::Close => {
                    if depth > 0 {
                        depth -= 1;
                    }

                    false
                }
                _ => false,
            })
        } {
            // Make sure we have [Open, Num, Num, Close] and retrieve the values.
            if let Some(&Token::Num(left_num)) = tokens.get(open_pos + 1)
                && let Some(&Token::Num(right_num)) = tokens.get(open_pos + 2)
                && let Some(&Token::Close) = tokens.get(open_pos + 3)
            {
                // Update the prev Num if we can find it.
                if let Some(prev_num_pos) = find_prev_num(tokens, open_pos)
                    && let Some(Token::Num(prev_num)) = tokens.get_mut(prev_num_pos)
                {
                    *prev_num += left_num;
                }

                // Update the next Num if we can find it.
                if let Some(next_num_pos) = find_next_num(tokens, open_pos + 3)
                    && let Some(Token::Num(next_num)) = tokens.get_mut(next_num_pos)
                {
                    *next_num += right_num;
                }

                // Replace the whole thing with Num(0).
                if let Some(token) = tokens.get_mut(open_pos) {
                    *token = Token::Num(0);
                    tokens.remove(open_pos + 3);
                    tokens.remove(open_pos + 2);
                    tokens.remove(open_pos + 1);
                }
            }

            return true;
        }

        false
    }

    /// Performs the "split" action on the Vec of [Token]s representing a [SnailfishNum] one time
    /// (left-most occurrence).
    ///
    /// Return true if tokens has been modified. Otherwise false.
    fn split(tokens: &mut Vec<Token>) -> bool {
        if let Some(pos) = tokens
            .iter()
            .position(|token| matches!(token, Token::Num(d) if *d >= 10))
            && let Some(&Token::Num(d)) = tokens.get(pos)
            && let Some(token) = tokens.get_mut(pos)
        {
            *token = Token::Open;
            tokens.insert(pos + 1, Token::Num(d / 2));
            tokens.insert(pos + 2, Token::Num(d.div_ceil(2)));
            tokens.insert(pos + 3, Token::Close);

            return true;
        }

        false
    }

    /// Finds the pos of the first [Token::Num] to the *left* of from_pos.
    fn find_prev_num(tokens: &[Token], from_pos: usize) -> Option<usize> {
        tokens[..=from_pos]
            .iter()
            .rev()
            .position(|token| matches!(token, Token::Num(_)))
            .map(|offset| from_pos - offset)
    }

    /// Finds the pos of the first [Token::Num] to the *right* of from_pos.
    fn find_next_num(tokens: &[Token], from_pos: usize) -> Option<usize> {
        tokens[from_pos..]
            .iter()
            .position(|token| matches!(token, Token::Num(_)))
            .map(|offset| from_pos + offset)
    }

    /// Calculates the magnitude of the Vec of [Token]s representing a [SnailfishNum].
    fn magnitude(tokens: &[Token]) -> Option<u32> {
        // If tokens appears to be a single Num, return the value directly.
        if let Some(&Token::Num(num)) = tokens.first() {
            return Some(num);
        }

        // If tokens appears to be a pair, split into 2 and calculate accordingly.
        if let Some(&Token::Open) = tokens.first()
            && let Some(&Token::Close) = tokens.last()
        {
            let tokens = &tokens[1..tokens.len() - 1]; // omit the brackets
            let right_offset = find_right_half(tokens)?;
            if tokens.len() <= right_offset {
                return None;
            }

            let left = &tokens[..right_offset];
            let right = &tokens[right_offset..];

            return Some(3 * magnitude(left)? + 2 * magnitude(right)?);
        }

        None
    }

    /// Finds the pos in the Vec of [Token]s where the right half begins.
    ///
    /// tokens must have the wrapping [Token::Open] and [Token::Close] removed i.e. the first item
    /// in tokens is the beginning of the left half.
    fn find_right_half(tokens: &[Token]) -> Option<usize> {
        let mut depth = 0;

        for (pos, token) in tokens.iter().enumerate() {
            match token {
                Token::Open => depth += 1,
                Token::Close => {
                    if depth == 0 {
                        return None;
                    }

                    depth -= 1;

                    if depth == 0 {
                        return Some(pos + 1);
                    }
                }
                Token::Num(_) => {
                    if pos == 0 {
                        // Left half is a single Num.
                        return Some(1);
                    }
                }
            }
        }

        None
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 4140);
        }

        #[test]
        fn test_1_a() {
            let tokens = vec![
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Num(4),
                Token::Num(3),
                Token::Close,
                Token::Num(4),
                Token::Close,
                Token::Num(4),
                Token::Close,
                Token::Open,
                Token::Num(7),
                Token::Open,
                Token::Open,
                Token::Num(8),
                Token::Num(4),
                Token::Close,
                Token::Num(9),
                Token::Close,
                Token::Close,
                Token::Close,
            ];
            let other = vec![Token::Open, Token::Num(1), Token::Num(1), Token::Close];

            assert_eq!(
                concat(tokens, other),
                [
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Num(4),
                    Token::Num(3),
                    Token::Close,
                    Token::Num(4),
                    Token::Close,
                    Token::Num(4),
                    Token::Close,
                    Token::Open,
                    Token::Num(7),
                    Token::Open,
                    Token::Open,
                    Token::Num(8),
                    Token::Num(4),
                    Token::Close,
                    Token::Num(9),
                    Token::Close,
                    Token::Close,
                    Token::Close,
                    Token::Open,
                    Token::Num(1),
                    Token::Num(1),
                    Token::Close,
                    Token::Close
                ]
            );
        }

        #[test]
        fn test_1_b() {
            let mut tokens = vec![
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Num(4),
                Token::Num(3),
                Token::Close,
                Token::Num(4),
                Token::Close,
                Token::Num(4),
                Token::Close,
                Token::Open,
                Token::Num(7),
                Token::Open,
                Token::Open,
                Token::Num(8),
                Token::Num(4),
                Token::Close,
                Token::Num(9),
                Token::Close,
                Token::Close,
                Token::Close,
                Token::Open,
                Token::Num(1),
                Token::Num(1),
                Token::Close,
                Token::Close,
            ];

            assert!(explode(&mut tokens));
            assert_eq!(
                tokens,
                [
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Num(0),
                    Token::Num(7),
                    Token::Close,
                    Token::Num(4),
                    Token::Close,
                    Token::Open,
                    Token::Num(7),
                    Token::Open,
                    Token::Open,
                    Token::Num(8),
                    Token::Num(4),
                    Token::Close,
                    Token::Num(9),
                    Token::Close,
                    Token::Close,
                    Token::Close,
                    Token::Open,
                    Token::Num(1),
                    Token::Num(1),
                    Token::Close,
                    Token::Close,
                ]
            );
        }

        #[test]
        fn test_1_c() {
            let mut tokens = vec![
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Num(0),
                Token::Num(7),
                Token::Close,
                Token::Num(4),
                Token::Close,
                Token::Open,
                Token::Num(15),
                Token::Open,
                Token::Num(0),
                Token::Num(13),
                Token::Close,
                Token::Close,
                Token::Close,
                Token::Open,
                Token::Num(1),
                Token::Num(1),
                Token::Close,
                Token::Close,
            ];

            assert!(split(&mut tokens));
            assert_eq!(
                tokens,
                [
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Open,
                    Token::Num(0),
                    Token::Num(7),
                    Token::Close,
                    Token::Num(4),
                    Token::Close,
                    Token::Open,
                    Token::Open,
                    Token::Num(7),
                    Token::Num(8),
                    Token::Close,
                    Token::Open,
                    Token::Num(0),
                    Token::Num(13),
                    Token::Close,
                    Token::Close,
                    Token::Close,
                    Token::Open,
                    Token::Num(1),
                    Token::Num(1),
                    Token::Close,
                    Token::Close,
                ]
            );
        }

        #[test]
        fn test_1_d() {
            let num = "[[[[4,3],4],4],[7,[[8,4],9]]]"
                .parse::<SnailfishNum>()
                .unwrap();
            let other = "[1,1]".parse().unwrap();

            let sum = num + other;

            let expected = "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]".parse().unwrap();

            assert_eq!(sum, expected);
            assert_eq!(sum.magnitude().unwrap(), 1384);
        }

        #[test]
        fn test_1_e() {
            let input = r"[1,1]
[2,2]
[3,3]
[4,4]";

            let nums = input
                .lines()
                .map(str::parse::<SnailfishNum>)
                .collect::<Result<Vec<_>>>()
                .unwrap();

            let sum = nums.into_iter().sum::<SnailfishNum>();

            let expected = "[[[[1,1],[2,2]],[3,3]],[4,4]]".parse().unwrap();

            assert_eq!(sum, expected);
            assert_eq!(sum.magnitude().unwrap(), 445);
        }

        #[test]
        fn test_1_f() {
            let input = r"[1,1]
[2,2]
[3,3]
[4,4]
[5,5]";

            let nums = input
                .lines()
                .map(str::parse::<SnailfishNum>)
                .collect::<Result<Vec<_>>>()
                .unwrap();

            let sum = nums.into_iter().sum::<SnailfishNum>();

            let expected = "[[[[3,0],[5,3]],[4,4]],[5,5]]".parse().unwrap();

            assert_eq!(sum, expected);
            assert_eq!(sum.magnitude().unwrap(), 791);
        }

        #[test]
        fn test_1_g() {
            let input = r"[1,1]
[2,2]
[3,3]
[4,4]
[5,5]
[6,6]";

            let nums = input
                .lines()
                .map(str::parse::<SnailfishNum>)
                .collect::<Result<Vec<_>>>()
                .unwrap();

            let sum = nums.into_iter().sum::<SnailfishNum>();

            let expected = "[[[[5,0],[7,4]],[5,5]],[6,6]]".parse().unwrap();

            assert_eq!(sum, expected);
            assert_eq!(sum.magnitude().unwrap(), 1137);
        }

        #[test]
        fn test_1_h() {
            let input = r"[[[0,[4,5]],[0,0]],[[[4,5],[2,6]],[9,5]]]
[7,[[[3,7],[4,3]],[[6,3],[8,8]]]]
[[2,[[0,8],[3,4]]],[[[6,7],1],[7,[1,6]]]]
[[[[2,4],7],[6,[0,5]]],[[[6,8],[2,8]],[[2,1],[4,5]]]]
[7,[5,[[3,8],[1,4]]]]
[[2,[2,2]],[8,[8,1]]]
[2,9]
[1,[[[9,3],9],[[9,0],[0,7]]]]
[[[5,[7,4]],7],1]
[[[[4,2],2],6],[8,7]]";

            let nums = input
                .lines()
                .map(str::parse::<SnailfishNum>)
                .collect::<Result<Vec<_>>>()
                .unwrap();

            let sum = nums.into_iter().sum::<SnailfishNum>();

            let expected = "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]"
                .parse()
                .unwrap();

            assert_eq!(sum, expected);
            assert_eq!(sum.magnitude().unwrap(), 3488);
        }

        #[test]
        fn test_1_i() {
            let num = "[[1,2],[[3,4],5]]".parse::<SnailfishNum>().unwrap();

            assert_eq!(num.magnitude().unwrap(), 143);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 3993);
        }
    }
}
