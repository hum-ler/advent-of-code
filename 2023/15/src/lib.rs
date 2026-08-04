use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        if !input.is_ascii() {
            bail!("Input is not ASCII");
        }

        Ok(input.split_terminator(',').map(hash).sum())
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        if !input.is_ascii() {
            bail!("Input is not ASCII");
        }

        let mut lens_boxes: LensBoxes = std::array::from_fn(|_| Default::default());

        input
            .split_terminator(',')
            .try_for_each(|instruction| execute(instruction, &mut lens_boxes))?;

        Ok(focusing_power(&lens_boxes))
    }

    fn hash(input: &str) -> usize {
        input
            .chars()
            .fold(0, |acc, ch| ((acc + ch as usize) * 17) & 255)
    }

    struct Lens<'a> {
        label: &'a str,
        focal_length: u8,
    }

    type LensBoxes<'a> = [Vec<Lens<'a>>; 256];

    fn execute<'a>(instruction: &'a str, lens_boxes: &mut LensBoxes<'a>) -> Result<()> {
        if instruction.ends_with('-') {
            let Some(label) = instruction.strip_suffix('-') else {
                bail!("Cannot extract label from input: {}", instruction);
            };

            let index = hash(label);

            if let Some(lens_box) = lens_boxes.get_mut(index) {
                lens_box.retain(|lens| lens.label != label);
            } else {
                bail!("Cannot get box at index: {}", index);
            }
        } else if instruction.contains('=') {
            let Some((label, focal_length)) = instruction.split_once('=') else {
                bail!(
                    "Cannot split input into label and focal length: {}",
                    instruction
                );
            };

            let focal_length = focal_length.parse()?;

            let index = hash(label);

            let Some(lens_box) = lens_boxes.get_mut(index) else {
                bail!("Cannot get box at index: {}", index);
            };

            if let Some(lens) = lens_box.iter_mut().find(|lens| lens.label == label) {
                lens.focal_length = focal_length;
            } else {
                lens_box.push(Lens {
                    label,
                    focal_length,
                });
            }
        } else {
            bail!("Invalid instruction: {}", instruction)
        }

        Ok(())
    }

    fn focusing_power(lens_boxes: &LensBoxes) -> usize {
        lens_boxes
            .iter()
            .enumerate()
            .map(|(index, lens_box)| {
                lens_box
                    .iter()
                    .enumerate()
                    .map(|(slot, lens)| (index + 1) * (slot + 1) * lens.focal_length as usize)
                    .sum::<usize>()
            })
            .sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "rn=1,cm-,qp=3,cm=2,qp-,pc=4,ot=9,ab=5,pc-,pc=6,ot=7";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 1320);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 145);
        }
    }
}
