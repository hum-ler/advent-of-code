use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::range::RangeInclusive;

    use anyhow::{Context, Result, bail};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let intcode = input.parse::<Intcode>()?;

        (0..50)
            .map(|x| {
                (0..50)
                    .map(|y| get_value_at_x_y(intcode.clone(), x, y))
                    .sum::<Result<isize>>()
            })
            .sum()
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        let intcode = input.parse::<Intcode>()?;

        // Gauge the gradients of the left and right edges of the beam and solve for y.
        //
        // .......
        //  ...TOOR
        //   ..OOOO.
        //    .OOOO..
        //     LOOO...
        //
        // At the target top-left corner (T):
        //  (i) x_target = x_right - 99, y_target = y_right     = m_right * x_right
        // (ii) x_target = x_left      , y_target = y_left - 99 = m_left * x_left - 99
        //
        // Equating we have:
        //                 x_left = x_right - 99
        //      m_right * x_right = m_left * x_left - 99
        //   => m_right * x_right = m_left * x_right - 99 m_left - 99
        //   =>           x_right = -99 (m_left + 1) / (m_right - m_left)
        //   =>       y = y_right = -99 m_right (m_left + 1) / (m_right - m_left)

        let range_at_500 = get_range_at_y(&intcode, 0, 500)?;
        let m_left = 500.0 / range_at_500.start as f64;
        let m_right = 500.0 / range_at_500.last as f64;
        let x_right = -99.0 * (m_left + 1.0) / (m_right - m_left) - 100.0;
        let y_right = m_right * x_right;

        // Give ourselves a bit of buffer and then test each row one by one.
        let x_offset = x_right.ceil() as isize - 99 - 5;
        let y_offset = y_right.ceil() as isize - 5;
        let mut ranges = vec![get_range_at_y(&intcode, x_offset, y_offset)?];
        for y in y_offset + 1.. {
            let range = get_range_at_y(&intcode, ranges[(y - y_offset - 1) as usize].start, y)?;
            ranges.push(range);

            if ranges.len() >= 100
                && ranges[(y - y_offset - 99) as usize].last
                    >= ranges[(y - y_offset) as usize].start + 99
            {
                break;
            }
        }

        Ok(ranges[ranges.len() - 1].start * 10000 + (ranges.len() - 1 - 99) as isize + y_offset)
    }

    /// Gets the value at pos (x, y).
    fn get_value_at_x_y(mut intcode: Intcode, x: isize, y: isize) -> Result<isize> {
        intcode.input_array.push(x);
        intcode.input_array.push(y);
        intcode.run()?;

        intcode
            .output_array
            .first()
            .copied()
            .context("Cannot get output from program")
    }

    /// Gets the range of x for which value at (x, y) is 1.
    ///
    /// Use from_x to avoid checking positions where 1 cannot occur.
    ///
    /// y must be >= 5, otherwise there might not be a range at all.
    fn get_range_at_y(intcode: &Intcode, from_x: isize, y: isize) -> Result<RangeInclusive<isize>> {
        if y < 5 {
            bail!("y is too small");
        }

        let mut start: Option<isize> = None;
        let mut last: Option<isize> = None;

        for x in from_x.. {
            match get_value_at_x_y(intcode.clone(), x, y)? {
                0 => {
                    if start.is_some() {
                        last = Some(x - 1);
                    }
                }
                1 => start = start.or(Some(x)),
                d => bail!("Unexpected output: {}", d),
            }

            if let Some(start) = start
                && let Some(last) = last
            {
                return Ok((start..=last).into());
            }
        }

        unreachable!()
    }
}
