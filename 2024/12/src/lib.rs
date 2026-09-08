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

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let garden = input.parse::<Garden>()?;

        Ok(fencing_price_using_perimeter(&garden))
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let garden = input.parse::<Garden>()?;

        Ok(fencing_price_using_sides(&garden))
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Garden {
        /// \[\[region_id]]
        regions: Vec<Vec<u32>>,

        size: usize,
    }

    impl std::str::FromStr for Garden {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let plots = s
                .lines()
                .map(|line| line.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>();

            let size = plots.len();
            if size == 0 {
                bail!("Input is empty");
            }

            if !plots.iter().all(|row| row.len() == size) {
                bail!("Input is not square");
            }

            let regions = Self::convert_plots_to_regions(plots, size)?;

            Ok(Self { regions, size })
        }
    }

    impl Garden {
        /// Gives each region an unique ID, even if multiple regions share the same plot char.
        fn convert_plots_to_regions(plots: Vec<Vec<char>>, size: usize) -> Result<Vec<Vec<u32>>> {
            let mut regions = vec![vec![None; size]; size];
            let mut next_region_id = 0;

            for row in 0..size {
                while let Some(col) = regions[row].iter().position(Option::is_none) {
                    Self::flood_fill_region(
                        (row, col),
                        next_region_id,
                        &plots,
                        &mut regions,
                        size,
                    )?;

                    next_region_id += 1;
                }
            }

            regions
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|region_id| {
                            if let Some(region_id) = region_id {
                                Ok(region_id)
                            } else {
                                Err(anyhow!("regions is not completely filled in"))
                            }
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect()
        }

        fn flood_fill_region(
            pos: Pos,
            region: u32,
            plots: &[Vec<char>],
            regions: &mut [Vec<Option<u32>>],
            size: usize,
        ) -> Result<()> {
            let (row, col) = pos;
            let Some(plot) = plots.get(row).and_then(|row| row.get(col)) else {
                bail!("Cannot get plot as char");
            };

            let mut queue = VecDeque::from([pos]);

            while let Some((row, col)) = queue.pop_front() {
                if let Some(region_ref) = regions.get_mut(row).and_then(|row| row.get_mut(col))
                    && region_ref.is_none()
                    && let Some(plot_ref) = plots.get(row).and_then(|row| row.get(col))
                    && plot_ref == plot
                {
                    *region_ref = Some(region);

                    if row > 0 {
                        queue.push_back((row - 1, col));
                    }
                    if col + 1 < size {
                        queue.push_back((row, col + 1));
                    }
                    if row + 1 < size {
                        queue.push_back((row + 1, col));
                    }
                    if col > 0 {
                        queue.push_back((row, col - 1));
                    }
                }
            }

            Ok(())
        }
    }

    fn fencing_price_using_perimeter(garden: &Garden) -> u32 {
        let mut area: HashMap<u32, u32> = Default::default();
        let mut perimeter: HashMap<u32, u32> = Default::default();

        garden
            .regions
            .iter()
            .enumerate()
            .for_each(|(row, region_ids)| {
                region_ids.iter().enumerate().for_each(|(col, &region_id)| {
                    *area.entry(region_id).or_default() += 1;

                    let perimeter = perimeter.entry(region_id).or_default();

                    if row == 0 || garden.regions[row - 1][col] != region_id {
                        *perimeter += 1;
                    }
                    if col + 1 == garden.size || garden.regions[row][col + 1] != region_id {
                        *perimeter += 1;
                    }
                    if row + 1 == garden.size || garden.regions[row + 1][col] != region_id {
                        *perimeter += 1;
                    }
                    if col == 0 || garden.regions[row][col - 1] != region_id {
                        *perimeter += 1;
                    }
                })
            });

        area.iter()
            .map(|(region, area)| area * perimeter[region])
            .sum()
    }

    fn fencing_price_using_sides(garden: &Garden) -> u32 {
        // Count the corners to determine the sides for a region.

        let mut area: HashMap<u32, u32> = Default::default();
        let mut sides: HashMap<u32, u32> = Default::default();

        garden
            .regions
            .iter()
            .enumerate()
            .for_each(|(row, region_ids)| {
                region_ids.iter().enumerate().for_each(|(col, &region_id)| {
                    *area.entry(region_id).or_default() += 1;

                    let sides = sides.entry(region_id).or_default();

                    // 270°
                    let diff_top = row == 0 || garden.regions[row - 1][col] != region_id;
                    let diff_right =
                        col + 1 == garden.size || garden.regions[row][col + 1] != region_id;
                    let diff_bottom =
                        row + 1 == garden.size || garden.regions[row + 1][col] != region_id;
                    let diff_left = col == 0 || garden.regions[row][col - 1] != region_id;

                    if diff_top && diff_right {
                        *sides += 1;
                    }
                    if diff_right && diff_bottom {
                        *sides += 1;
                    }
                    if diff_bottom && diff_left {
                        *sides += 1;
                    }
                    if diff_left && diff_top {
                        *sides += 1;
                    }

                    // 90°
                    let diff_top_right = row == 0
                        || col + 1 == garden.size
                        || garden.regions[row - 1][col + 1] != region_id;
                    let diff_bottom_right = row + 1 == garden.size
                        || col + 1 == garden.size
                        || garden.regions[row + 1][col + 1] != region_id;
                    let diff_bottom_left = row + 1 == garden.size
                        || col == 0
                        || garden.regions[row + 1][col - 1] != region_id;
                    let diff_top_left =
                        row == 0 || col == 0 || garden.regions[row - 1][col - 1] != region_id;

                    if !diff_top && !diff_right && diff_top_right {
                        *sides += 1;
                    }
                    if !diff_right && !diff_bottom && diff_bottom_right {
                        *sides += 1;
                    }
                    if !diff_bottom && !diff_left && diff_bottom_left {
                        *sides += 1;
                    }
                    if !diff_left && !diff_top && diff_top_left {
                        *sides += 1;
                    }
                });
            });

        area.iter().map(|(region, area)| area * sides[region]).sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT_A: &str = "AAAA
BBCD
BBCC
EEEC";

        const INPUT_B: &str = "OOOOO
OXOXO
OOOOO
OXOXO
OOOOO";

        const INPUT_C: &str = "RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT_A).unwrap(), 140);
            assert_eq!(part_1(INPUT_B).unwrap(), 772);
            assert_eq!(part_1(INPUT_C).unwrap(), 1930);
        }

        #[test]
        fn example_2_a() {
            assert_eq!(part_2(INPUT_A).unwrap(), 80);
            assert_eq!(part_2(INPUT_B).unwrap(), 436);
            assert_eq!(part_2(INPUT_C).unwrap(), 1206);
        }

        #[test]
        fn example_2_b() {
            let input = "EEEEE
EXXXX
EEEEE
EXXXX
EEEEE";

            assert_eq!(part_2(input).unwrap(), 236);
        }

        #[test]
        fn example_2_c() {
            let input = "AAAAAA
AAABBA
AAABBA
ABBAAA
ABBAAA
AAAAAA";

            assert_eq!(part_2(input).unwrap(), 368);
        }
    }
}
