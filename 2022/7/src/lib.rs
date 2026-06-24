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
        let dir_sizes = parse_input_into_dir_sizes(input)?;

        Ok(dir_sizes.values().filter(|&size| *size <= 100000).sum())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let dir_sizes = parse_input_into_dir_sizes(input)?;

        let Some(space_required) = dir_sizes
            .get(&String::from("/"))
            .and_then(|space_used| 70000000u32.checked_sub(*space_used))
            .and_then(|space_free| 30000000u32.checked_sub(space_free))
        else {
            bail!("Cannot calculate space required");
        };

        dir_sizes
            .into_values()
            .filter(|size| *size >= space_required)
            .min()
            .context("Cannot find smallest dir to delete")
    }

    fn parse_input_into_dir_sizes(input: &str) -> Result<HashMap<String, u32>> {
        let mut dir_sizes = HashMap::new();
        let mut curr_dir = Vec::new();

        for line in input.lines() {
            match line {
                "$ cd /" => curr_dir = vec![""],
                "$ cd .." => {
                    if curr_dir.len() < 2 {
                        bail!("Curr dir underflow");
                    }

                    curr_dir.pop().context("Cannot pop curr dir")?;
                }
                s if s.starts_with("$ cd ") => {
                    let Some(dir) = s.strip_prefix("$ cd ") else {
                        bail!("Cannot extract dir from line: {}", line);
                    };

                    curr_dir.push(dir);
                }
                "$ ls" => {}
                s if s.starts_with("dir ") => {}

                // Size must not start with 0.
                // A directory without any file (directly or indirectly) will not be recorded.
                s if s.starts_with(|ch: char| matches!(ch, '1'..='9')) => {
                    if curr_dir.is_empty() {
                        bail!("Curr dir is not initialised");
                    }

                    let Some((size, _file)) = s.split_once(' ') else {
                        bail!("Cannot split input into size and file: {}", line);
                    };

                    let size = size.parse::<u32>()?;

                    // Add size to every level of the curr dir hierarchy.
                    for len in 1..=curr_dir.len() {
                        let curr_dir = if len == 1 {
                            String::from("/")
                        } else {
                            curr_dir[..len].join("/")
                        };

                        *dir_sizes.entry(curr_dir).or_default() += size;
                    }
                }
                _ => bail!("Unhandled line: {}", line),
            }
        }

        Ok(dir_sizes)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"$ cd /
$ ls
dir a
14848514 b.txt
8504156 c.dat
dir d
$ cd a
$ ls
dir e
29116 f
2557 g
62596 h.lst
$ cd e
$ ls
584 i
$ cd ..
$ cd ..
$ cd d
$ ls
4060174 j
8033020 d.log
5626152 d.ext
7214296 k";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 95437);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 24933642);
        }
    }
}
