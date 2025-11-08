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
        cmp::Ordering,
        collections::{HashMap, HashSet},
    };

    use anyhow::{Context, Result, anyhow};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let asteroids = parse_input_into_asteroids(input)?;

        asteroids
            .iter()
            .map(|asteroid| {
                asteroids
                    .iter()
                    .filter(|&other| has_direct_line_of_sight(asteroid, other, &asteroids))
                    .count()
            })
            .max()
            .context("Cannot find max direct line of sight")
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut asteroids = parse_input_into_asteroids(input)?;

        let station = *asteroids
            .iter()
            .max_by_key(|&asteroid| {
                asteroids
                    .iter()
                    .filter(|&other| has_direct_line_of_sight(asteroid, other, &asteroids))
                    .count()
            })
            .context("Cannot find station location")?;
        asteroids.remove(&station);

        let ord = map_asteroids_to_ord(&station, &asteroids);

        ord.get(199)
            .map(|asteroid_ord| {
                let (x, y) = asteroid_ord.abs_pos;
                x * 100 + y
            })
            .context("Cannot find 200th asteroid to be destroyed")
    }

    /// (x, y)
    type Pos = (usize, usize);

    fn parse_input_into_asteroids(input: &str) -> Result<HashSet<Pos>> {
        input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.char_indices().filter_map(move |(x, ch)| match ch {
                    '#' => Some(Ok((x, y))),
                    '.' => None,
                    _ => Some(Err(anyhow!("Invalid input: {}", ch))),
                })
            })
            .collect()
    }

    fn gcd(mut a: usize, mut b: usize) -> usize {
        while b != 0 {
            (a, b) = (b, a % b);
        }

        a
    }

    fn step_size(asteroid: &Pos, other: &Pos) -> (usize, usize) {
        match (asteroid.0.abs_diff(other.0), asteroid.1.abs_diff(other.1)) {
            (0, 0) => (0, 0),
            (0, 1..) => (0, 1),
            (1.., 0) => (1, 0),
            (x_diff, y_diff) => {
                let gcd = gcd(x_diff, y_diff);

                (x_diff / gcd, y_diff / gcd)
            }
        }
    }

    fn has_direct_line_of_sight(asteroid: &Pos, other: &Pos, asteroids: &HashSet<Pos>) -> bool {
        if asteroid == other {
            return false;
        }

        let (x_step, y_step) = step_size(asteroid, other);

        let x_iter: Box<dyn Iterator<Item = usize>> = match asteroid.0.cmp(&other.0) {
            Ordering::Equal => Box::new([asteroid.0].into_iter().cycle()),
            Ordering::Less => Box::new((asteroid.0..other.0).step_by(x_step).skip(1)),
            Ordering::Greater => Box::new((other.0..asteroid.0).step_by(x_step).skip(1).rev()),
        };
        let y_iter: Box<dyn Iterator<Item = usize>> = match asteroid.1.cmp(&other.1) {
            Ordering::Equal => Box::new([asteroid.1].into_iter().cycle()),
            Ordering::Less => Box::new((asteroid.1..other.1).step_by(y_step).skip(1)),
            Ordering::Greater => Box::new((other.1..asteroid.1).step_by(y_step).skip(1).rev()),
        };

        for pos in x_iter.zip(y_iter) {
            if asteroids.contains(&pos) {
                return false;
            }
        }

        true
    }

    /// Represents a quadrant about the origin.
    ///
    /// ```text
    ///                y
    ///      top left  ↑  top right
    ///        --------+-------→ x
    ///   bottom left  |  bottom right
    /// ```
    #[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
    enum Quadrant {
        TopRight,
        BottomRight,
        BottomLeft,
        TopLeft,
    }

    /// (x, y)
    type Coord = (isize, isize);

    /// A simplified fraction.
    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Ratio {
        numerator: usize,
        denominator: usize,
    }

    impl Ord for Ratio {
        fn cmp(&self, other: &Self) -> Ordering {
            (self.numerator * other.denominator).cmp(&(other.numerator * self.denominator))
        }
    }

    impl PartialOrd for Ratio {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl Ratio {
        /// Creates a new [Ratio] by simplifying the given fraction.
        ///
        /// Panics if the denominator is 0!
        fn new(numerator: usize, denominator: usize) -> Self {
            assert_ne!(denominator, 0);

            let gcd = gcd(numerator, denominator);

            Self {
                numerator: numerator / gcd,
                denominator: denominator / gcd,
            }
        }
    }

    /// Represents an angle about an origin.
    ///
    /// ```text
    ///                           y
    ///      quadrant = top left  ↑  quadrant = top right
    ///         ratio = -y / -x   |     ratio = x / y
    ///                         ↗ | ↘
    ///                   --------+-------→ x
    ///                         ↖ | ↙
    ///   quadrant = bottom left  |  quadrant = bottom right
    ///      ratio = -x / y       |     ratio = -y / x
    /// ```
    ///
    /// The origin (0, 0) itself cannot have an associated angle (denominator will be 0!)
    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    struct Angle {
        quadrant: Quadrant,
        ratio: Ratio,
    }

    impl From<&Coord> for Angle {
        fn from(value: &Coord) -> Self {
            let (x, y) = *value;

            match (x, y) {
                (0.., ..0) => Self {
                    quadrant: Quadrant::TopRight,
                    ratio: Ratio::new(x.unsigned_abs(), y.unsigned_abs()),
                },
                (1.., 0..) => Self {
                    quadrant: Quadrant::BottomRight,
                    ratio: Ratio::new(y.unsigned_abs(), x.unsigned_abs()),
                },
                (..=0, 1..) => Self {
                    quadrant: Quadrant::BottomLeft,
                    ratio: Ratio::new(x.unsigned_abs(), y.unsigned_abs()),
                },
                (..0, ..=0) => Self {
                    quadrant: Quadrant::TopLeft,
                    ratio: Ratio::new(y.unsigned_abs(), x.unsigned_abs()),
                },
                (0, 0) => unreachable!("(0, 0) cannot have an associated Angle"),
            }
        }
    }

    impl Ord for Angle {
        fn cmp(&self, other: &Self) -> Ordering {
            match self.quadrant.cmp(&other.quadrant) {
                Ordering::Equal => {}
                ord => return ord,
            }

            self.ratio.cmp(&other.ratio)
        }
    }

    impl PartialOrd for Angle {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    /// Converts the given asteroids into sorted [AsteroidOrd]s.
    ///
    /// Uses the station as the origin for the rel [Coord]s.
    fn map_asteroids_to_ord(station: &Pos, asteroids: &HashSet<Pos>) -> Vec<AsteroidOrd> {
        // Convert from Pos to Coord, to Angle. Group all the coords that map to the same angle.
        let mut angles: HashMap<Angle, Vec<(Pos, Coord)>> = HashMap::new();
        asteroids.iter().for_each(|asteroid| {
            let rel_coord = abs_pos_to_rel_coord(station, asteroid);
            let angle = Angle::from(&rel_coord);

            angles
                .entry(angle)
                .or_default()
                .push((*asteroid, rel_coord));
        });

        // For each angle, arrange the coords by distance from the origin.
        angles.iter_mut().for_each(|(_, asteroids_at_angle)| {
            asteroids_at_angle.sort_by_key(|(_, coord)| distance_from_origin(coord))
        });

        // Flatten into a sorted collection of AsteroidOrds.
        let mut asteroid_ords = angles
            .into_iter()
            .flat_map(|(angle, asteroids_at_angle)| {
                asteroids_at_angle.into_iter().enumerate().map(
                    move |(rank, (abs_pos, rel_coord))| AsteroidOrd {
                        abs_pos,
                        rel_coord,
                        angle,
                        rank,
                    },
                )
            })
            .collect::<Vec<_>>();
        asteroid_ords.sort();

        asteroid_ords
    }

    /// The ord of an asteroid.
    #[derive(Eq, PartialEq)]
    struct AsteroidOrd {
        /// [Pos] of the asteroid.
        abs_pos: Pos,

        /// [Coord] of the asteroid, with the station as origin.
        rel_coord: Coord,

        /// [Angle] of the asteroid, with the station as origin.
        angle: Angle,

        /// The rank (or index) for this asteroid to be destroyed when compared to other asteroids
        /// having the same [Angle]. This is determined by the asteroids' relative distance from the
        /// origin.
        rank: usize,
    }

    impl Ord for AsteroidOrd {
        fn cmp(&self, other: &Self) -> Ordering {
            match self.rank.cmp(&other.rank) {
                Ordering::Equal => {}
                ord => return ord,
            }

            self.angle.cmp(&other.angle)
        }
    }

    impl PartialOrd for AsteroidOrd {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    fn distance_from_origin(coord: &Coord) -> usize {
        coord.0.unsigned_abs() + coord.1.unsigned_abs()
    }

    fn abs_pos_to_rel_coord(station: &Pos, asteroid: &Pos) -> Coord {
        (
            asteroid.0 as isize - station.0 as isize,
            asteroid.1 as isize - station.1 as isize,
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let input = r".#..#
.....
#####
....#
...##";

            assert_eq!(part_1(input).unwrap(), 8);
        }

        #[test]
        fn example_1_b() {
            let input = r"......#.#.
#..#.#....
..#######.
.#.#.###..
.#..#.....
..#....#.#
#..#....#.
.##.#..###
##...#..#.
.#....####";

            assert_eq!(part_1(input).unwrap(), 33);
        }

        #[test]
        fn example_1_c() {
            let input = r"#.#...#.#.
.###....#.
.#....#...
##.#.#.#.#
....#.#.#.
.##..###.#
..#...##..
..##....##
......#...
.####.###.";

            assert_eq!(part_1(input).unwrap(), 35);
        }

        #[test]
        fn example_1_d() {
            let input = r".#..#..###
####.###.#
....###.#.
..###.##.#
##.##.#.#.
....###..#
..#.#..#.#
#..#.#.###
.##...##.#
.....#.#..";

            assert_eq!(part_1(input).unwrap(), 41);
        }

        #[test]
        fn example_1_e() {
            let input = r".#..##.###...#######
##.############..##.
.#.######.########.#
.###.#######.####.#.
#####.##.#.##.###.##
..#####..#.#########
####################
#.####....###.#.#.##
##.#################
#####.##.###..####..
..######..##.#######
####.##.####...##..#
.#####..#.######.###
##...#.##########...
#.##########.#######
.####.#.###.###.#.##
....##.##.###..#####
.#.#.###########.###
#.#.#.#####.####.###
###.##.####.##.#..##";

            assert_eq!(part_1(input).unwrap(), 210);
        }

        #[test]
        fn example_2() {
            let input = r".#..##.###...#######
##.############..##.
.#.######.########.#
.###.#######.####.#.
#####.##.#.##.###.##
..#####..#.#########
####################
#.####....###.#.#.##
##.#################
#####.##.###..####..
..######..##.#######
####.##.####...##..#
.#####..#.######.###
##...#.##########...
#.##########.#######
.####.#.###.###.#.##
....##.##.###..#####
.#.#.###########.###
#.#.#.#####.####.###
###.##.####.##.#..##";

            assert_eq!(part_2(input).unwrap(), 802);
        }
    }
}
