use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::Ordering, collections::HashSet};

    use anyhow::{Result, anyhow};
    use itertools::Itertools;
    use pathfinding::prelude::{astar_bag_collect, bfs};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let grid = parse_input_into_grid(input)?;

        run(grid)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let grid = parse_input_into_grid(input)?;

        run_without_elf_casualty(grid)
    }

    /// (row, col)
    type Pos = (usize, usize);

    #[derive(Clone, Copy)]
    enum Tile {
        Wall,
        OpenCavern,
        Unit(Unit),
    }

    #[derive(Clone, Copy, PartialEq)]
    enum UnitId {
        Goblin(u8),
        Elf(u8),
    }

    #[derive(Clone, Copy)]
    struct Unit {
        id: UnitId,
        pos: Pos,
        attack_power: u8,
        hit_points: u8,
    }

    impl Unit {
        fn new(id: UnitId, pos: Pos) -> Self {
            Self {
                id,
                pos,
                attack_power: 3,
                hit_points: 200,
            }
        }
    }

    enum RoundOutcome {
        Unresolved,
        Resolved,
        ElfCasualty,
    }

    fn parse_input_into_grid(input: &str) -> Result<Vec<Vec<Tile>>> {
        let mut running_id = 0;
        input
            .lines()
            .enumerate()
            .map(|(row, line)| {
                line.char_indices()
                    .map(|(col, ch)| match ch {
                        '#' => Ok(Tile::Wall),
                        '.' => Ok(Tile::OpenCavern),
                        'G' => {
                            running_id += 1;

                            Ok(Tile::Unit(Unit::new(
                                UnitId::Goblin(running_id),
                                (row, col),
                            )))
                        }
                        'E' => {
                            running_id += 1;

                            Ok(Tile::Unit(Unit::new(UnitId::Elf(running_id), (row, col))))
                        }
                        _ => Err(anyhow!("Invalid tile: {}", ch)),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect()
    }

    /// Conducts combat between Goblins and Elves until one side is victorious.
    ///
    /// Returns the "outcome" of the combat (full round completeds x hit points of remaining units).
    fn run(mut grid: Vec<Vec<Tile>>) -> Result<u32> {
        let mut full_rounds = 0;
        loop {
            match round(&mut grid, false)? {
                RoundOutcome::Unresolved => full_rounds += 1,
                RoundOutcome::Resolved => {
                    let remaining_hit_points = grid
                        .into_iter()
                        .flatten()
                        .filter_map(|tile| {
                            if let Tile::Unit(Unit { hit_points, .. }) = tile {
                                Some(hit_points as u32)
                            } else {
                                None
                            }
                        })
                        .sum::<u32>();

                    return Ok(full_rounds * remaining_hit_points);
                }
                RoundOutcome::ElfCasualty => unreachable!(),
            }
        }
    }

    /// Conducts combat between Goblins and Elves, gradually increasing Elf attack power until the
    /// Elves are victorious without casualty.
    ///
    /// Returns the "outcome" of the combat (full round completeds x hit points of remaining units).
    fn run_without_elf_casualty(grid: Vec<Vec<Tile>>) -> Result<u32> {
        'outer: for elf_attack_power in 4.. {
            let mut grid = grid.clone();

            // Update Elf attack power.
            grid.iter_mut().for_each(|tiles| {
                tiles.iter_mut().for_each(|tile| {
                    if let Tile::Unit(Unit {
                        id: UnitId::Elf(_),
                        attack_power,
                        ..
                    }) = tile
                    {
                        *attack_power = elf_attack_power
                    }
                });
            });

            let mut full_rounds = 0;
            loop {
                match round(&mut grid, true)? {
                    RoundOutcome::Unresolved => full_rounds += 1,
                    RoundOutcome::Resolved => {
                        let remaining_hit_points = grid
                            .into_iter()
                            .flatten()
                            .filter_map(|tile| {
                                if let Tile::Unit(Unit { hit_points, .. }) = tile {
                                    Some(hit_points as u32)
                                } else {
                                    None
                                }
                            })
                            .sum::<u32>();

                        return Ok(full_rounds * remaining_hit_points);
                    }
                    _ => continue 'outer,
                }
            }
        }

        unreachable!()
    }

    /// Conducts one round of combat.
    fn round(grid: &mut [Vec<Tile>], report_elf_casualty: bool) -> Result<RoundOutcome> {
        for id in initiative(grid) {
            let Some(mut attacker) = copy_unit(id, grid) else {
                continue;
            };

            let defenders = match id {
                UnitId::Goblin(_) => copy_elves(grid),
                UnitId::Elf(_) => copy_goblins(grid),
            };
            if defenders.is_empty() {
                return Ok(RoundOutcome::Resolved);
            }

            let mut in_range_defender = first_in_range_defender(&attacker, &defenders);
            if in_range_defender.is_none()
                && let Some(pos) = step_towards_defender(&attacker, &defenders, grid)
            {
                let (prev_row, prev_col) = attacker.pos;

                // Update the actual attacker and the local copy.
                let Some(update_attacker) = find_unit_by_id_mut(id, grid) else {
                    return Err(anyhow!("Cannot get attacker for updating"));
                };
                update_attacker.pos = pos;
                attacker.pos = pos;

                // Move the actual attacker in the grid.
                let (next_row, next_col) = pos;
                grid[next_row][next_col] = grid[prev_row][prev_col];
                grid[prev_row][prev_col] = Tile::OpenCavern;

                in_range_defender = first_in_range_defender(&attacker, &defenders);
            }

            if let Some(Unit { id, hit_points, .. }) = in_range_defender {
                if *hit_points <= attacker.attack_power {
                    remove_unit_by_id(*id, grid);

                    if report_elf_casualty && let UnitId::Elf(_) = *id {
                        return Ok(RoundOutcome::ElfCasualty);
                    }
                } else {
                    let Some(update_defender) = find_unit_by_id_mut(*id, grid) else {
                        return Err(anyhow!("Cannot get defender for updating"));
                    };

                    update_defender.hit_points -= attacker.attack_power;
                }
            }
        }

        Ok(RoundOutcome::Unresolved)
    }

    fn find_unit_by_id_mut(id: UnitId, grid: &mut [Vec<Tile>]) -> Option<&mut Unit> {
        grid.iter_mut().find_map(|tiles| {
            tiles.iter_mut().find_map(|tile| {
                if let Tile::Unit(unit) = tile
                    && unit.id == id
                {
                    Some(unit)
                } else {
                    None
                }
            })
        })
    }

    fn remove_unit_by_id(id: UnitId, grid: &mut [Vec<Tile>]) {
        if let Some((row, col)) = grid.iter().enumerate().find_map(|(row, tiles)| {
            tiles.iter().enumerate().find_map(|(col, tile)| {
                if let Tile::Unit(unit) = tile
                    && unit.id == id
                {
                    Some((row, col))
                } else {
                    None
                }
            })
        }) {
            grid[row][col] = Tile::OpenCavern;
        }
    }

    fn copy_unit(id: UnitId, grid: &[Vec<Tile>]) -> Option<Unit> {
        grid.iter().find_map(|tiles| {
            tiles.iter().find_map(|tile| {
                if let Tile::Unit(unit) = tile
                    && unit.id == id
                {
                    Some(*unit)
                } else {
                    None
                }
            })
        })
    }

    fn copy_goblins(grid: &[Vec<Tile>]) -> Vec<Unit> {
        grid.iter()
            .flat_map(|tiles| {
                tiles.iter().filter_map(|tile| {
                    if let Tile::Unit(unit) = tile
                        && matches!(unit.id, UnitId::Goblin(_))
                    {
                        Some(*unit)
                    } else {
                        None
                    }
                })
            })
            .collect()
    }

    fn copy_elves(grid: &[Vec<Tile>]) -> Vec<Unit> {
        grid.iter()
            .flat_map(|tiles| {
                tiles.iter().filter_map(|tile| {
                    if let Tile::Unit(unit) = tile
                        && matches!(unit.id, UnitId::Elf(_))
                    {
                        Some(*unit)
                    } else {
                        None
                    }
                })
            })
            .collect()
    }

    fn initiative(grid: &[Vec<Tile>]) -> Vec<UnitId> {
        let mut unit_positions = grid
            .iter()
            .flat_map(|tiles| {
                tiles.iter().filter_map(|tile| {
                    if let Tile::Unit(unit) = tile {
                        Some((unit.pos, unit.id))
                    } else {
                        None
                    }
                })
            })
            .collect::<Vec<_>>();
        unit_positions.sort_by_key(|t| t.0);

        unit_positions.into_iter().map(|t| t.1).collect()
    }

    fn step_towards_defender(
        attacker: &Unit,
        defenders: &[Unit],
        grid: &[Vec<Tile>],
    ) -> Option<Pos> {
        // Get the open spaces around the defenders.
        let potential_destinations = defenders
            .iter()
            .flat_map(|defender| {
                let (row, col) = defender.pos;

                [
                    (row - 1, col),
                    (row, col + 1),
                    (row + 1, col),
                    (row, col - 1),
                ]
                .into_iter()
                .filter(|&(row, col)| matches!(grid[row][col], Tile::OpenCavern))
            })
            .collect::<HashSet<_>>();

        // Narrow down to the open spaces that are nearest to the attacker.
        let mut nearest_destinations = potential_destinations
            .into_iter()
            .filter_map(|pos| {
                let distance = distance(&attacker.pos, &pos, grid)?;

                Some((pos, distance))
            })
            .min_set_by_key(|t| t.1);
        nearest_destinations.sort_by_key(|t| t.0);

        let nearest_destination = nearest_destinations.first().copied()?.0;

        // Narrow down to the movement to make.
        let mut next_positions = shortest_paths(&attacker.pos, &nearest_destination, grid)?
            .into_iter()
            .map(|shortest_path| shortest_path.get(1).copied())
            .collect::<Option<Vec<_>>>()?;
        next_positions.sort();

        next_positions.first().copied()
    }

    fn first_in_range_defender<'a>(attacker: &'a Unit, defenders: &'a [Unit]) -> Option<&'a Unit> {
        let (row, col) = attacker.pos;
        let range = [
            (row - 1, col),
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
        ];

        let mut in_range_defenders = defenders
            .iter()
            .filter(|&defender| range.contains(&defender.pos))
            .collect::<Vec<_>>();
        in_range_defenders.sort_by(|a, b| {
            match a.hit_points.cmp(&b.hit_points) {
                Ordering::Equal => {}
                cmp => return cmp,
            }

            a.pos.cmp(&b.pos)
        });

        in_range_defenders.first().copied()
    }

    /// Finds the distance of the shortest path between from and to [Pos]s.
    fn distance(from: &Pos, to: &Pos, grid: &[Vec<Tile>]) -> Option<usize> {
        bfs(from, |node| successors(node, grid), |node| node == to).map(|v| v.len())
    }

    /// Finds all shortest paths between from and to [Pos]s.
    fn shortest_paths(from: &Pos, to: &Pos, grid: &[Vec<Tile>]) -> Option<Vec<Vec<Pos>>> {
        astar_bag_collect(
            from,
            |node| successors_astar(node, grid),
            |_| 0,
            |node| node == to,
        )
        .map(|t| t.0)
    }

    fn successors(node: &Pos, grid: &[Vec<Tile>]) -> Vec<Pos> {
        let (row, col) = *node;

        [
            (row - 1, col),
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
        ]
        .into_iter()
        .filter(|&(row, col)| matches!(grid[row][col], Tile::OpenCavern))
        .collect()
    }

    fn successors_astar(node: &Pos, grid: &[Vec<Tile>]) -> Vec<(Pos, usize)> {
        successors(node, grid)
            .into_iter()
            .map(|pos| (pos, 1))
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"#######
#.G...#
#...EG#
#.#.#G#
#..G#E#
#.....#
#######";

            assert_eq!(part_1(input).unwrap(), 27730);
        }

        #[test]
        fn example_1_b() {
            let input = r"#######
#G..#E#
#E#E.E#
#G.##.#
#...#E#
#...E.#
#######";

            assert_eq!(part_1(input).unwrap(), 36334);
        }

        #[test]
        fn example_1_c() {
            let input = r"#######
#E..EG#
#.#G.E#
#E.##E#
#G..#.#
#..E#.#
#######";

            assert_eq!(part_1(input).unwrap(), 39514);
        }

        #[test]
        fn example_1_d() {
            let input = r"#######
#E.G#.#
#.#G..#
#G.#.G#
#G..#.#
#...E.#
#######";

            assert_eq!(part_1(input).unwrap(), 27755);
        }

        #[test]
        fn example_1_e() {
            let input = r"#######
#.E...#
#.#..G#
#.###.#
#E#G#G#
#...#G#
#######";

            assert_eq!(part_1(input).unwrap(), 28944);
        }

        #[test]
        fn example_1_f() {
            let input = r"#########
#G......#
#.E.#...#
#..##..G#
#...##..#
#...#...#
#.G...G.#
#.....G.#
#########";

            assert_eq!(part_1(input).unwrap(), 18740);
        }

        #[test]
        fn example_2_a() {
            let input = r"#######
#.G...#
#...EG#
#.#.#G#
#..G#E#
#.....#
#######";

            assert_eq!(part_2(input).unwrap(), 4988);
        }

        #[test]
        fn example_2_b() {
            let input = r"#######
#E..EG#
#.#G.E#
#E.##E#
#G..#.#
#..E#.#
#######";

            assert_eq!(part_2(input).unwrap(), 31284);
        }

        #[test]
        fn example_2_c() {
            let input = r"#######
#E.G#.#
#.#G..#
#G.#.G#
#G..#.#
#...E.#
#######";

            assert_eq!(part_2(input).unwrap(), 3478);
        }

        #[test]
        fn example_2_d() {
            let input = r"#######
#.E...#
#.#..G#
#.###.#
#E#G#G#
#...#G#
#######";

            assert_eq!(part_2(input).unwrap(), 6474);
        }

        #[test]
        fn example_2_e() {
            let input = r"#########
#G......#
#.E.#...#
#..##..G#
#...##..#
#...#...#
#.G...G.#
#.....G.#
#########";

            assert_eq!(part_2(input).unwrap(), 1140);
        }
    }
}
