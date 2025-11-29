use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use std::str::FromStr;

    use anyhow::{Result, anyhow, bail};
    use good_lp::{
        Expression, ProblemVariables, SolverModel, Variable, constraint, default_solver,
    };

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // This is a troll puzzle. Every region in the input is either:
        //  (i) so big that we can fit all the presents side-by-side without compressing; or
        // (ii) so small that we cannot fit all the presents even if we don't waste a single space.
        //
        // Let's do the fitting exercise for the examples. See
        // https://en.wikipedia.org/wiki/Dihedral_group, and search for info on 2D bin packing.

        let (presents, regions) = parse_input_into_presents_and_regions(input)?;

        let (success, _) = classify_regions(&regions, &presents);

        Ok(success.len())
    }

    /// (row, col)
    type Pos = (usize, usize);

    /// [rows of cols]
    type Shape = [[bool; 3]; 3];

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Present {
        shape: Shape,
    }

    impl FromStr for Present {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let shape = s
                .lines()
                .skip(1)
                .take(3)
                .map(|line| {
                    line.chars()
                        .take(3)
                        .map(|ch| match ch {
                            '#' => Ok(true),
                            '.' => Ok(false),
                            _ => Err(anyhow!("Invalid space element: {}", ch)),
                        })
                        .collect::<Result<Vec<_>>>()?
                        .try_into()
                        .map_err(|v| anyhow!("Cannot convert cols to array: {:?}", v))
                })
                .collect::<Result<Vec<_>>>()?
                .try_into()
                .map_err(|v| anyhow!("Cannot convert rows to array: {:?}", v))?;

            Ok(Self { shape })
        }
    }

    impl Present {
        fn variants(&self) -> Vec<Shape> {
            let mut uniq_shapes = Vec::new();

            (0..8)
                .scan(*self, |state, index| {
                    match index {
                        0 => {}
                        4 => *state = state.flip_horizontal(),
                        _ => *state = state.rotate_90(),
                    }

                    Some(state.shape)
                })
                .for_each(|variant| {
                    if !uniq_shapes.contains(&variant) {
                        uniq_shapes.push(variant);
                    }
                });

            uniq_shapes
        }

        fn flip_horizontal(&self) -> Self {
            let shape = [
                [self.shape[0][2], self.shape[0][1], self.shape[0][0]],
                [self.shape[1][2], self.shape[1][1], self.shape[1][0]],
                [self.shape[2][2], self.shape[2][1], self.shape[2][0]],
            ];

            Self { shape }
        }

        fn rotate_90(&self) -> Self {
            let shape = [
                [self.shape[2][0], self.shape[1][0], self.shape[0][0]],
                [self.shape[2][1], self.shape[1][1], self.shape[0][1]],
                [self.shape[2][2], self.shape[1][2], self.shape[0][2]],
            ];

            Self { shape }
        }

        fn area(&self) -> usize {
            self.shape
                .iter()
                .flatten()
                .filter(|&element| *element)
                .count()
        }
    }

    type Presents = [Present; 6];

    struct Region {
        width: u32,
        length: u32,
        quantities: [u32; 6],
    }

    impl FromStr for Region {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let Some((dims, quantities)) = s.split_once(": ") else {
                bail!("Cannot split input into dims and quantities: {}", s);
            };

            let Some((width, length)) = dims.split_once('x') else {
                bail!("Cannot split input into width and length: {}", dims);
            };

            let width = width.parse()?;
            let length = length.parse()?;

            let quantities = quantities
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?
                .try_into()
                .map_err(|v| anyhow!("Cannot convert quantities to array: {:?}", v))?;

            Ok(Self {
                width,
                length,
                quantities,
            })
        }
    }

    fn parse_input_into_presents_and_regions(input: &str) -> Result<(Presents, Vec<Region>)> {
        let chunks = input.split_terminator("\n\n").collect::<Vec<_>>();
        if chunks.len() != 7 {
            bail!("Invalid input: {}", input);
        }

        let presents = chunks[..6]
            .iter()
            .map(|chunk| chunk.parse::<Present>())
            .collect::<Result<Vec<_>>>()?;
        let presents = presents
            .try_into()
            .map_err(|v| anyhow!("Cannot convert presents to array: {:?}", v))?;

        let regions = chunks[6]
            .lines()
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;

        Ok((presents, regions))
    }

    /// Classifies the given regions into the set with quantities that will fit, and other set that
    /// will not fit.
    fn classify_regions<'a>(
        regions: &'a [Region],
        presents: &Presents,
    ) -> (Vec<&'a Region>, Vec<&'a Region>) {
        regions.iter().partition(|region| {
            // Check whether the presents will always fit without even compressing.
            let rows = region.length / 3;
            let cols = region.width / 3;
            let requested_quantity = region.quantities.iter().sum::<u32>();

            if rows * cols >= requested_quantity {
                return true;
            }

            // Check whether the presents will never fit even if 100% compact.
            let avail_area = (region.width * region.length) as usize;
            let requested_area = region
                .quantities
                .iter()
                .enumerate()
                .map(|(index, quantity)| *quantity as usize * presents[index].area())
                .sum::<usize>();

            if avail_area < requested_area {
                return false;
            }

            // Indeterminate, actually try to fit.
            try_fit(region, presents)
        })
    }

    /// Attempts to find a packing solution using CBC.
    fn try_fit(region: &Region, presents: &Presents) -> bool {
        let mut variables = ProblemVariables::new();
        let mut constraints = Vec::new();
        let mut placement_options: Vec<Vec<(Shape, Pos, Variable)>> = vec![Vec::new(); 6];
        let mut pos_cover: Vec<Vec<Vec<&Variable>>> =
            vec![vec![Vec::new(); region.width as usize]; region.length as usize];

        // Enumerate the placement options for every present, shape variant, and anchor pos (top
        // left corner). Create a variable to track each placement option.
        for index in (0..6).filter(|index| region.quantities[*index] > 0) {
            for shape in presents[index].variants() {
                for row in 0..region.length as usize - 2 {
                    for col in 0..region.width as usize - 2 {
                        let variable = variables.add(good_lp::variable::variable().binary());

                        placement_options[index].push((shape, (row, col), variable));
                    }
                }
            }
        }

        // Trace the placement options that contribute to coverage of a pos.
        for options in &placement_options {
            for (shape, (row_offset, col_offset), variable) in options {
                for (row, elements) in shape.iter().enumerate() {
                    for (col, element) in elements.iter().enumerate() {
                        if *element {
                            pos_cover[row + row_offset][col + col_offset].push(variable);
                        }
                    }
                }
            }
        }

        // Add constraints that limit each pos to 0 or 1 cover.
        for pos_cover in pos_cover.into_iter().flatten() {
            let total_pos_cover = pos_cover.into_iter().sum::<Expression>();

            constraints.push(constraint!(total_pos_cover <= 1));
        }

        // Add constraints that pin each present to the requested count.
        for (index, options) in placement_options.iter().enumerate() {
            let total_placement = options.iter().map(|t| t.2).sum::<Expression>();

            constraints.push(constraint!(total_placement == region.quantities[index]));
        }

        let mut solver = variables
            .minimise(0)
            .using(default_solver)
            .with_all(constraints);

        // Turn off logging, otherwise everything is dumped to stdout.
        solver.set_parameter("log", "0");

        solver.solve().is_ok()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = r"0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";

            assert_eq!(part_1(input).unwrap(), 2);
        }
    }
}
