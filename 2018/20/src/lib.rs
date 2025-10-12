use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::min, collections::HashMap};

    use anyhow::{Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let room_to_doors = map_room_to_door_count(input);

        room_to_doors
            .into_values()
            .max()
            .ok_or(anyhow!("Cannot find room that requires most doors"))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let room_to_doors = map_room_to_door_count(input);

        Ok(room_to_doors
            .into_values()
            .filter(|doors| *doors >= 1000)
            .count())
    }

    /// (row, col)
    type Pos = (isize, isize);

    fn map_room_to_door_count(regex: &str) -> HashMap<Pos, usize> {
        let mut cache = HashMap::new();
        map_room_to_door_count_helper(&mut regex.chars(), (0, 0), 0, &mut cache);

        cache
    }

    fn map_room_to_door_count_helper(
        iter: &mut impl Iterator<Item = char>,
        curr_room: Pos,
        curr_door_count: usize,
        cache: &mut HashMap<Pos, usize>,
    ) {
        let mut room = curr_room;
        let mut door_count = curr_door_count;
        while let Some(ch) = iter.next() {
            match ch {
                'N' => {
                    room = (room.0 - 1, room.1);
                    door_count += 1;

                    let min_door_count = cache.entry(room).or_insert(usize::MAX);
                    *min_door_count = min(*min_door_count, door_count);
                }
                'E' => {
                    room = (room.0, room.1 + 1);
                    door_count += 1;

                    let min_door_count = cache.entry(room).or_insert(usize::MAX);
                    *min_door_count = min(*min_door_count, door_count);
                }
                'S' => {
                    room = (room.0 + 1, room.1);
                    door_count += 1;

                    let min_door_count = cache.entry(room).or_insert(usize::MAX);
                    *min_door_count = min(*min_door_count, door_count);
                }
                'W' => {
                    room = (room.0, room.1 - 1);
                    door_count += 1;

                    let min_door_count = cache.entry(room).or_insert(usize::MAX);
                    *min_door_count = min(*min_door_count, door_count);
                }
                '(' => map_room_to_door_count_helper(iter, room, door_count, cache),
                ')' => break,
                '|' => {
                    // Switching branch, so reset to point of branching.
                    room = curr_room;
                    door_count = curr_door_count;
                }
                _ => {}
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("^WNE$").unwrap(), 3);
            assert_eq!(part_1("^ENWWW(NEEE|SSE(EE|N))$").unwrap(), 10);
            assert_eq!(
                part_1("^ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN$").unwrap(),
                18
            );
        }
    }
}
