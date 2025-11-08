use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{collections::HashMap, str::FromStr};

    use anyhow::{Context, Result, bail};
    use pathfinding::prelude::bfs;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let maze = input.parse::<Maze>()?;

        bfs(
            &maze.aa,
            |node| successors(node, &maze),
            |node| *node == maze.zz,
        )
        .map(|shortest_path| shortest_path.len() - 1)
        .context("Cannot find shortest path")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let maze = input.parse::<Maze>()?;

        bfs(
            &(maze.aa, 0),
            |node| successors_with_level(node, &maze),
            |node| *node == (maze.zz, 0),
        )
        .map(|shortest_path| shortest_path.len() - 1)
        .context("Cannot find shortest path")
    }

    /// (row, col)
    type Pos = (usize, usize);

    struct Maze {
        grid: Vec<Vec<char>>,
        portals: HashMap<Pos, Pos>,
        aa: Pos,
        zz: Pos,
    }

    impl FromStr for Maze {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let grid = s
                .lines()
                .map(|line| {
                    // Workaround trim trailing whitespace in IDE.
                    line.trim_start_matches('@')
                        .trim_end_matches('@')
                        .chars()
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

            let mut aa = None;
            let mut zz = None;
            let mut portals = HashMap::new();
            for (label, positions) in Self::find_portals(&grid) {
                match label {
                    ('A', 'A') => aa = positions.first().copied(),
                    ('Z', 'Z') => zz = positions.first().copied(),
                    _ => {
                        if positions.len() != 2 {
                            bail!(
                                "Incorrect number of positions for portal {:?}: {:?}",
                                label,
                                positions
                            );
                        }

                        portals.entry(positions[0]).or_insert(positions[1]);
                        portals.entry(positions[1]).or_insert(positions[0]);
                    }
                }
            }

            let aa = aa.context("Cannot find start pos")?;
            let zz = zz.context("Cannot find end pos")?;

            Ok(Self {
                grid,
                portals,
                aa,
                zz,
            })
        }
    }

    impl Maze {
        fn find_portals(grid: &[Vec<char>]) -> HashMap<(char, char), Vec<Pos>> {
            let mut portals: HashMap<(char, char), Vec<(usize, usize)>> = HashMap::new();

            for row in 1..grid.len() - 1 {
                for col in 1..grid.get(row).map_or(0, Vec::len) - 1 {
                    // Vertical label.
                    match (grid[row - 1][col], grid[row][col], grid[row + 1][col]) {
                        (a, b, '.') if a.is_ascii_uppercase() && b.is_ascii_uppercase() => {
                            portals.entry((a, b)).or_default().push((row + 1, col));
                        }
                        ('.', a, b) if a.is_ascii_uppercase() && b.is_ascii_uppercase() => {
                            portals.entry((a, b)).or_default().push((row - 1, col));
                        }
                        _ => {}
                    }

                    // Horizontal label.
                    match (grid[row][col - 1], grid[row][col], grid[row][col + 1]) {
                        (a, b, '.') if a.is_ascii_uppercase() && b.is_ascii_uppercase() => {
                            portals.entry((a, b)).or_default().push((row, col + 1));
                        }
                        ('.', a, b) if a.is_ascii_uppercase() && b.is_ascii_uppercase() => {
                            portals.entry((a, b)).or_default().push((row, col - 1));
                        }
                        _ => {}
                    }
                }
            }

            portals
        }
    }

    fn successors(node: &Pos, maze: &Maze) -> Vec<Pos> {
        let (row, col) = *node;

        let mut successors = [
            (row - 1, col),
            (row, col + 1),
            (row + 1, col),
            (row, col - 1),
        ]
        .into_iter()
        .filter(|&(row, col)| maze.grid[row][col] == '.')
        .collect::<Vec<_>>();

        if let Some(portal) = maze.portals.get(node) {
            successors.push(*portal);
        }

        successors
    }

    const MAX_LEVEL: u32 = 25;

    fn successors_with_level(node: &(Pos, u32), maze: &Maze) -> Vec<(Pos, u32)> {
        let ((row, col), level) = *node;

        // Set a hard limit.
        if level > MAX_LEVEL {
            return Vec::new();
        }

        let mut successors = [
            ((row - 1, col), level),
            ((row, col + 1), level),
            ((row + 1, col), level),
            ((row, col - 1), level),
        ]
        .into_iter()
        .filter(|&((row, col), _)| maze.grid[row][col] == '.')
        .collect::<Vec<_>>();

        if is_inner_portal(&(row, col), maze)
            && let Some(portal) = maze.portals.get(&(row, col))
        {
            successors.push((*portal, level + 1));
        }

        if level > 0
            && is_outer_portal(&(row, col), maze)
            && let Some(portal) = maze.portals.get(&(row, col))
        {
            successors.push((*portal, level - 1));
        }

        successors
    }

    fn is_outer_portal(pos: &Pos, maze: &Maze) -> bool {
        let rows = maze.grid.len();
        let cols = maze.grid.get(pos.0).map_or(0, Vec::len);

        maze.portals.contains_key(pos)
            && (pos.0 == 2 || pos.0 == rows - 3 || pos.1 == 2 || pos.1 == cols - 3)
    }

    fn is_inner_portal(pos: &Pos, maze: &Maze) -> bool {
        maze.portals.contains_key(pos) && !is_outer_portal(pos, maze)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r"@         A           @
@         A           @
@  #######.#########  @
@  #######.........#  @
@  #######.#######.#  @
@  #######.#######.#  @
@  #######.#######.#  @
@  #####  B    ###.#  @
@BC...##  C    ###.#  @
@  ##.##       ###.#  @
@  ##...DE  F  ###.#  @
@  #####    G  ###.#  @
@  #########.#####.#  @
@DE..#######...###.#  @
@  #.#########.###.#  @
@FG..#########.....#  @
@  ###########.#####  @
@             Z       @
@             Z       @";

            assert_eq!(part_1(input).unwrap(), 23);
        }

        #[test]
        fn example_1_b() {
            let input = r"@                   A               @
@                   A               @
@  #################.#############  @
@  #.#...#...................#.#.#  @
@  #.#.#.###.###.###.#########.#.#  @
@  #.#.#.......#...#.....#.#.#...#  @
@  #.#########.###.#####.#.#.###.#  @
@  #.............#.#.....#.......#  @
@  ###.###########.###.#####.#.#.#  @
@  #.....#        A   C    #.#.#.#  @
@  #######        S   P    #####.#  @
@  #.#...#                 #......VT@
@  #.#.#.#                 #.#####  @
@  #...#.#               YN....#.#  @
@  #.###.#                 #####.#  @
@DI....#.#                 #.....#  @
@  #####.#                 #.###.#  @
@ZZ......#               QG....#..AS@
@  ###.###                 #######  @
@JO..#.#.#                 #.....#  @
@  #.#.#.#                 ###.#.#  @
@  #...#..DI             BU....#..LF@
@  #####.#                 #.#####  @
@YN......#               VT..#....QG@
@  #.###.#                 #.###.#  @
@  #.#...#                 #.....#  @
@  ###.###    J L     J    #.#.###  @
@  #.....#    O F     P    #.#...#  @
@  #.###.#####.#.#####.#####.###.#  @
@  #...#.#.#...#.....#.....#.#...#  @
@  #.#####.###.###.#.#.#########.#  @
@  #...#.#.....#...#.#.#.#.....#.#  @
@  #.###.#####.###.###.#.#.#######  @
@  #.#.........#...#.............#  @
@  #########.###.###.#############  @
@           B   J   C               @
@           U   P   P               @";

            assert_eq!(part_1(input).unwrap(), 58);
        }

        #[test]
        fn example_2_a() {
            let input = r"@         A           @
@         A           @
@  #######.#########  @
@  #######.........#  @
@  #######.#######.#  @
@  #######.#######.#  @
@  #######.#######.#  @
@  #####  B    ###.#  @
@BC...##  C    ###.#  @
@  ##.##       ###.#  @
@  ##...DE  F  ###.#  @
@  #####    G  ###.#  @
@  #########.#####.#  @
@DE..#######...###.#  @
@  #.#########.###.#  @
@FG..#########.....#  @
@  ###########.#####  @
@             Z       @
@             Z       @";

            assert_eq!(part_2(input).unwrap(), 26);
        }

        #[test]
        fn example_2_b() {
            let input = r"@                   A               @
@                   A               @
@  #################.#############  @
@  #.#...#...................#.#.#  @
@  #.#.#.###.###.###.#########.#.#  @
@  #.#.#.......#...#.....#.#.#...#  @
@  #.#########.###.#####.#.#.###.#  @
@  #.............#.#.....#.......#  @
@  ###.###########.###.#####.#.#.#  @
@  #.....#        A   C    #.#.#.#  @
@  #######        S   P    #####.#  @
@  #.#...#                 #......VT@
@  #.#.#.#                 #.#####  @
@  #...#.#               YN....#.#  @
@  #.###.#                 #####.#  @
@DI....#.#                 #.....#  @
@  #####.#                 #.###.#  @
@ZZ......#               QG....#..AS@
@  ###.###                 #######  @
@JO..#.#.#                 #.....#  @
@  #.#.#.#                 ###.#.#  @
@  #...#..DI             BU....#..LF@
@  #####.#                 #.#####  @
@YN......#               VT..#....QG@
@  #.###.#                 #.###.#  @
@  #.#...#                 #.....#  @
@  ###.###    J L     J    #.#.###  @
@  #.....#    O F     P    #.#...#  @
@  #.###.#####.#.#####.#####.###.#  @
@  #...#.#.#...#.....#.....#.#...#  @
@  #.#####.###.###.#.#.#########.#  @
@  #...#.#.....#...#.#.#.#.....#.#  @
@  #.###.#####.###.###.#.#.#######  @
@  #.#.........#...#.............#  @
@  #########.###.###.#############  @
@           B   J   C               @
@           U   P   P               @";

            assert!(part_2(input).is_err());
        }

        #[test]
        fn example_2_c() {
            let input = r"@             Z L X W       C                 @
@             Z P Q B       K                 @
@  ###########.#.#.#.#######.###############  @
@  #...#.......#.#.......#.#.......#.#.#...#  @
@  ###.#.#.#.#.#.#.#.###.#.#.#######.#.#.###  @
@  #.#...#.#.#...#.#.#...#...#...#.#.......#  @
@  #.###.#######.###.###.#.###.###.#.#######  @
@  #...#.......#.#...#...#.............#...#  @
@  #.#########.#######.#.#######.#######.###  @
@  #...#.#    F       R I       Z    #.#.#.#  @
@  #.###.#    D       E C       H    #.#.#.#  @
@  #.#...#                           #...#.#  @
@  #.###.#                           #.###.#  @
@  #.#....OA                       WB..#.#..ZH@
@  #.###.#                           #.#.#.#  @
@CJ......#                           #.....#  @
@  #######                           #######  @
@  #.#....CK                         #......IC@
@  #.###.#                           #.###.#  @
@  #.....#                           #...#.#  @
@  ###.###                           #.#.#.#  @
@XF....#.#                         RF..#.#.#  @
@  #####.#                           #######  @
@  #......CJ                       NM..#...#  @
@  ###.#.#                           #.###.#  @
@RE....#.#                           #......RF@
@  ###.###        X   X       L      #.#.#.#  @
@  #.....#        F   Q       P      #.#.#.#  @
@  ###.###########.###.#######.#########.###  @
@  #.....#...#.....#.......#...#.....#.#...#  @
@  #####.#.###.#######.#######.###.###.#.#.#  @
@  #.......#.......#.#.#.#.#...#...#...#.#.#  @
@  #####.###.#####.#.#.#.#.###.###.#.###.###  @
@  #.......#.....#.#...#...............#...#  @
@  #############.#.#.###.###################  @
@               A O F   N                     @
@               A A D   M                     @";

            assert_eq!(part_2(input).unwrap(), 396);
        }
    }
}
