use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        cmp::{max, min},
        collections::HashMap,
        thread,
    };

    use anyhow::{Result, anyhow, bail};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (mut intcode, input_stream, output_stream) = Intcode::new(input)?;

        let join_handle = thread::spawn(move || intcode.run());

        let mut panels: HashMap<Pos, isize> = HashMap::new();
        let mut pos = (0, 0);
        let mut direction = Direction::Up;
        loop {
            let prev_colour = if panels.contains_key(&pos) {
                panels[&pos]
            } else {
                0
            };

            let Ok(()) = input_stream.send(prev_colour) else {
                break;
            };

            let Ok(new_colour) = output_stream.recv() else {
                break;
            };
            *panels.entry(pos).or_default() = new_colour;

            match output_stream.recv()? {
                0 => direction.turn_left(),
                1 => direction.turn_right(),
                x => bail!("Invalid turn: {}", x),
            }
            pos = direction.forward(pos);
        }

        join_handle
            .join()
            .map_err(|error| anyhow!("{:?}", error))??;

        Ok(panels.len())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        let (mut intcode, input_stream, output_stream) = Intcode::new(input)?;

        let join_handle = thread::spawn(move || intcode.run());

        let mut pos = (0, 0);
        let mut direction = Direction::Up;
        let mut panels: HashMap<Pos, isize> = HashMap::new();
        panels.entry(pos).or_insert(1);

        loop {
            let colour = panels.entry(pos).or_default();

            let Ok(()) = input_stream.send(*colour) else {
                break;
            };

            let Ok(new_colour) = output_stream.recv() else {
                break;
            };
            *colour = new_colour;

            match output_stream.recv()? {
                0 => direction.turn_left(),
                1 => direction.turn_right(),
                x => bail!("Invalid turn: {}", x),
            }
            pos = direction.forward(pos);
        }

        join_handle
            .join()
            .map_err(|error| anyhow!("{:?}", error))??;

        paint_hull(&panels)
    }

    /// (row, col)
    type Pos = (isize, isize);

    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl Direction {
        fn turn_left(&mut self) {
            *self = match self {
                Self::Up => Self::Left,
                Self::Right => Self::Up,
                Self::Down => Self::Right,
                Self::Left => Self::Down,
            };
        }

        fn turn_right(&mut self) {
            *self = match self {
                Self::Up => Self::Right,
                Self::Right => Self::Down,
                Self::Down => Self::Left,
                Self::Left => Self::Up,
            };
        }

        fn forward(&self, pos: Pos) -> Pos {
            let (row, col) = pos;

            match self {
                Self::Up => (row - 1, col),
                Self::Right => (row, col + 1),
                Self::Down => (row + 1, col),
                Self::Left => (row, col - 1),
            }
        }
    }

    fn bounding_box<'a>(positions: impl Iterator<Item = &'a Pos>) -> (Pos, Pos) {
        positions.fold(
            ((isize::MAX, isize::MAX), (isize::MIN, isize::MIN)),
            |acc, pos| {
                (
                    (min(acc.0.0, pos.0), min(acc.0.1, pos.1)),
                    (max(acc.1.0, pos.0), max(acc.1.1, pos.1)),
                )
            },
        )
    }

    fn paint_hull(panels: &HashMap<Pos, isize>) -> Result<String> {
        let (top_left, bottom_right) = bounding_box(panels.keys());

        let mut output = String::new();
        for row in top_left.0..=bottom_right.0 {
            for col in top_left.1..=bottom_right.1 {
                match panels.get(&(row, col)) {
                    Some(0) | None => output.push('.'),
                    Some(1) => output.push('#'),
                    Some(x) => bail!("Invalid colour: {}", x),
                }
            }
            if row != bottom_right.0 {
                output.push('\n');
            }
        }

        Ok(output)
    }
}
