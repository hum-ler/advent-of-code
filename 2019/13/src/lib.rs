use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashSet, thread};

    use anyhow::{Context, Result, anyhow};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let (mut intcode, _, output_stream) = Intcode::new(input)?;

        let join_handle = thread::spawn(move || intcode.run());

        let mut blocks = HashSet::new();
        while let Ok(x) = output_stream.recv() {
            let y = output_stream.recv().context("Unexpected end of stream")?;
            let tile = output_stream.recv().context("Unexpected end of stream")?;

            if tile == 2 {
                blocks.insert((x, y));
            }
        }

        join_handle
            .join()
            .map_err(|error| anyhow!("{:?}", error))??;

        Ok(blocks.len())
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        // At start up, the game will draw the entire screen once. After that, it will only refresh
        // the tiles that need updating. What we have to do is to keep track of the rel positions of
        // the ball and paddle, and keep nudging the paddle towards the ball.

        let (mut intcode, input_stream, output_stream) = Intcode::new(input)?;

        intcode.set(0, 2);
        let join_handle = thread::spawn(move || intcode.run());

        let mut score = None;
        let mut ball_pos = None;
        let mut paddle_pos = None;
        while let Ok(x) = output_stream.recv() {
            // Always collect output in 3s.
            let y = output_stream.recv().context("Unexpected end of stream")?;
            let tile = output_stream.recv().context("Unexpected end of stream")?;

            match (x, y, tile) {
                (-1, 0, tile) => score = Some(tile),
                (x, _, 3) => paddle_pos = Some(x),
                (x, _, 4) => ball_pos = Some(x),
                _ => {}
            }

            // Make the next move once we have enough info.
            if ball_pos.is_some() && paddle_pos.is_some() {
                match ball_pos.cmp(&paddle_pos) {
                    Ordering::Less => {
                        input_stream.send(-1)?;
                        ball_pos = None;
                        paddle_pos = None;
                    }
                    Ordering::Greater => {
                        input_stream.send(1)?;
                        ball_pos = None;
                        paddle_pos = None;
                    }
                    Ordering::Equal => {
                        // The game will not update the paddle if we send 0.

                        input_stream.send(0)?;
                        ball_pos = None;
                    }
                }
            }
        }

        join_handle
            .join()
            .map_err(|error| anyhow!("{:?}", error))??;

        score.context("Cannot get final score")
    }
}
