use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, VecDeque};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<String> {
        let dance_moves = input
            .split_terminator(',')
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        dance(16, 1, &dance_moves)
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let dance_moves = input
            .split_terminator(',')
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        dance(16, 1000000000, &dance_moves)
    }

    enum DanceMove {
        Spin(usize),
        Exchange(usize, usize),
        Partner(u8, u8),
    }

    impl std::str::FromStr for DanceMove {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.is_ascii() {
                bail!("Invalid input (not ASCII): {}", s);
            }

            if s.starts_with('s') {
                let Some(size) = s.strip_prefix('s') else {
                    bail!("Cannot extract size from input: {}", s);
                };

                let size = size.parse()?;

                Ok(Self::Spin(size))
            } else if s.starts_with('x') {
                let Some((a, b)) = s.strip_prefix('x').and_then(|s| s.split_once('/')) else {
                    bail!("Cannot split input into A and B: {}", s);
                };

                let a = a.parse()?;
                let b = b.parse()?;

                Ok(Self::Exchange(a, b))
            } else if s.starts_with('p') {
                let Some((a, b)) = s.strip_prefix('p').and_then(|s| s.split_once('/')) else {
                    bail!("Cannot split input into A and B: {}", s);
                };

                let Some(a) = a.bytes().next() else {
                    bail!("Cannot get value of A: {}", a);
                };
                let Some(b) = b.bytes().next() else {
                    bail!("Cannot get value of B: {}", b);
                };

                Ok(Self::Partner(a, b))
            } else {
                Err(anyhow!("Invalid dance move: {}", s))
            }
        }
    }

    impl DanceMove {
        fn exec(&self, programs: &mut VecDeque<u8>) -> Result<()> {
            match self {
                Self::Spin(size) => {
                    if *size > programs.len() {
                        bail!("Invalid size for programs ({}): {}", programs.len(), size,);
                    }

                    programs.rotate_right(*size);
                }
                Self::Exchange(a, b) => {
                    if *a > programs.len() || *b > programs.len() {
                        bail!(
                            "Invalid indices into programs ({}): {}, {}",
                            programs.len(),
                            a,
                            b,
                        );
                    }

                    programs.swap(*a, *b);
                }
                Self::Partner(a, b) => {
                    let Some(a) = programs.iter().position(|program| program == a) else {
                        bail!("Cannot find pos of a: {}", *a as char);
                    };
                    let Some(b) = programs.iter().position(|program| program == b) else {
                        bail!("Cannot find pos of b: {}", *b as char);
                    };

                    programs.swap(a, b);
                }
            }

            Ok(())
        }
    }

    fn dance(size: usize, cycles: usize, dance_moves: &[DanceMove]) -> Result<String> {
        if size > 26 {
            bail!("Size exceeds lowercase letters: {}", size);
        }

        let mut programs = VecDeque::from_iter((b'a'..=b'z').take(size));

        // Maintain history and search for a repeating cycle.
        let mut index = 0;
        let mut remaining_cycles = None;
        let mut history = HashMap::new();
        history.entry(programs.clone()).or_insert(index);

        loop {
            for dance_move in dance_moves {
                dance_move.exec(&mut programs)?;
            }

            index += 1;
            if index == cycles {
                break;
            }

            // Manage history.
            if !history.contains_key(&programs) {
                history.entry(programs.clone()).or_insert(cycles);
            } else {
                // Found a repeat.

                let period = index - history[&programs];
                remaining_cycles = Some((cycles - index) % period);

                break;
            }
        }

        // Finish off the remaining dances if we found a repeat.
        if let Some(remaining_cycles) = remaining_cycles {
            for _ in 0..remaining_cycles {
                for dance_move in dance_moves {
                    dance_move.exec(&mut programs)?;
                }
            }
        }

        Ok(String::from_utf8(Vec::from(programs))?)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(
                dance(
                    5,
                    1,
                    &[
                        DanceMove::Spin(1),
                        DanceMove::Exchange(3, 4),
                        DanceMove::Partner(b'e', b'b')
                    ]
                )
                .unwrap(),
                "baedc"
            );
        }

        #[test]
        fn example_2() {
            assert_eq!(
                dance(
                    5,
                    2,
                    &[
                        DanceMove::Spin(1),
                        DanceMove::Exchange(3, 4),
                        DanceMove::Partner(b'e', b'b')
                    ]
                )
                .unwrap(),
                "ceadb"
            );
        }
    }
}
