use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::HashSet;

    use anyhow::{Result, anyhow, bail};
    use itertools::Itertools;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        largest_3_circuits(input, 1000)
    }

    pub(super) fn part_2(input: &str) -> Result<u64> {
        let junction_boxes = parse_input_into_junction_boxes(input)?;

        let distances = junction_boxes
            .iter()
            .tuple_combinations()
            .map(|(junction_box_1, junction_box_2)| {
                (
                    (junction_box_1, junction_box_2),
                    distance(junction_box_1, junction_box_2),
                )
            })
            .sorted_unstable_by(|a, b| a.1.total_cmp(&b.1))
            .collect::<Vec<_>>();

        // Keep assigning pairs to circuits until:
        //  (i) we have a single giant circuit; and
        // (ii) every junction box is included.
        let mut circuits: Vec<HashSet<&JunctionBox>> = Vec::new();
        let mut connected_junction_boxes = HashSet::new();

        for ((junction_box_1, junction_box_2), _) in distances {
            insert_connection(&mut circuits, junction_box_1, junction_box_2);
            connected_junction_boxes.insert(junction_box_1);
            connected_junction_boxes.insert(junction_box_2);

            if circuits.len() == 1 && connected_junction_boxes.len() == junction_boxes.len() {
                return Ok(junction_box_1.0 * junction_box_2.0);
            }
        }

        Err(anyhow!(
            "Cannot connect all junction boxes into a single circuit"
        ))
    }

    /// (x, y, z)
    type JunctionBox = (u64, u64, u64);

    fn distance(junction_box: &JunctionBox, other: &JunctionBox) -> f64 {
        (((junction_box.0.abs_diff(other.0)).pow(2)
            + (junction_box.1.abs_diff(other.1)).pow(2)
            + (junction_box.2.abs_diff(other.2)).pow(2)) as f64)
            .sqrt()
    }

    /// Finds the product of the 3 largest circuit sizes after a specific num of connections.
    fn largest_3_circuits(input: &str, pairs_to_connect: usize) -> Result<usize> {
        let junction_boxes = parse_input_into_junction_boxes(input)?;

        let distances = junction_boxes
            .iter()
            .tuple_combinations()
            .map(|(junction_box_1, junction_box_2)| {
                (
                    (junction_box_1, junction_box_2),
                    distance(junction_box_1, junction_box_2),
                )
            })
            .sorted_unstable_by(|a, b| a.1.total_cmp(&b.1))
            .collect::<Vec<_>>();

        // Assign the pairs to circuits as we connect them.
        let mut circuits: Vec<HashSet<&JunctionBox>> = Vec::new();

        distances.into_iter().take(pairs_to_connect).for_each(
            |((junction_box_1, junction_box_2), _)| {
                insert_connection(&mut circuits, junction_box_1, junction_box_2)
            },
        );

        Ok(circuits
            .into_iter()
            .map(|circuit| circuit.len())
            .sorted_unstable()
            .rev()
            .dedup()
            .take(3)
            .product())
    }

    fn parse_input_into_junction_boxes(input: &str) -> Result<Vec<JunctionBox>> {
        input
            .lines()
            .map(|line| {
                let junction_box = line
                    .split_terminator(',')
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;
                if junction_box.len() != 3 {
                    bail!("Invalid junction box: {}", line);
                }

                Ok((junction_box[0], junction_box[1], junction_box[2]))
            })
            .collect()
    }

    /// Inserts a connection between 2 junction boxes into circuits, merging existing circuits if
    /// necessary.
    fn insert_connection<'a>(
        circuits: &mut Vec<HashSet<&'a JunctionBox>>,
        junction_box_1: &'a JunctionBox,
        junction_box_2: &'a JunctionBox,
    ) {
        let junction_box_1_existing_circuit = circuits
            .iter()
            .position(|circuit| circuit.contains(junction_box_1));
        let junction_box_2_existing_circuit = circuits
            .iter()
            .position(|circuit| circuit.contains(junction_box_2));

        match (
            junction_box_1_existing_circuit,
            junction_box_2_existing_circuit,
        ) {
            // Both boxes are new.
            (None, None) => circuits.push(HashSet::from([junction_box_1, junction_box_2])),

            // One of the boxes is already in a circuit. Add the other box into the same
            // circuit.
            (Some(pos), None) | (None, Some(pos)) => {
                let mut existing_circuit = circuits.remove(pos);

                existing_circuit.insert(junction_box_1);
                existing_circuit.insert(junction_box_2);

                circuits.push(existing_circuit);
            }

            // Both boxes are in the same circuit.
            (Some(pos_1), Some(pos_2)) if pos_1 == pos_2 => {}

            // The boxes are in separate circuits. Merge the 2 circuits into 1.
            (Some(pos_1), Some(pos_2)) => {
                let mut existing_circuit;

                if pos_1 > pos_2 {
                    existing_circuit = circuits.remove(pos_1);
                    existing_circuit.extend(circuits.remove(pos_2));
                } else {
                    existing_circuit = circuits.remove(pos_2);
                    existing_circuit.extend(circuits.remove(pos_1));
                }

                circuits.push(existing_circuit);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = r"162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

        #[test]
        fn example_1() {
            assert_eq!(largest_3_circuits(INPUT, 10).unwrap(), 40);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 25272);
        }
    }
}
