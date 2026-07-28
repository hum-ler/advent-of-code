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

    use anyhow::{Context, Result, bail};
    use itertools::Itertools;
    use nalgebra::{Matrix4, Point3, matrix, point};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // Between each pair of scanners a & b, we want to find unique distances n & m that separate
        // a triplet of beacons i, j & k:
        //               Beacon_a_i       Beacon_a_j       Beacon_a_k
        //   Scanner_a:     ( ) <----------> ( ) <----------> ( )
        //                       Distance_n       Distance_m
        //   Scanner_b:     ( ) <----------> ( ) <----------> ( )
        //               Beacon_b_i       Beacon_b_j       Beacon_b_k
        //
        // After that, we can derive a transformation that can align the basis of scanner a to that
        // of scanner b, or vice versa.
        //
        // Note that we are not using nalgebra's builtin transformations because they require
        // floating point.

        let mut scanners = parse_input_into_scanners(input)?;
        if scanners.is_empty() {
            bail!("scanners is empty");
        }

        update_transformations(&mut scanners);

        // Transform and collect all beacons into a set.
        let Some(beacons) = scanners
            .into_iter()
            .flat_map(|scanner| {
                scanner.beacons.into_iter().map(move |beacon| {
                    Some(Point3::from_homogeneous(
                        scanner.transform? * beacon.to_homogeneous(),
                    ))
                })
            })
            .collect::<Option<HashSet<_>>>()
        else {
            bail!("Cannot convert every beacon");
        };

        Ok(beacons.len())
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let mut scanners = parse_input_into_scanners(input)?;
        if scanners.is_empty() {
            bail!("scanners is empty");
        }

        update_transformations(&mut scanners);

        let Some(distances) = scanners
            .iter()
            .array_combinations()
            .map(|[scanner, other]| {
                let distance = manhattan_distance(
                    &Point3::from_homogeneous(scanner.transform? * ORIGIN.to_homogeneous())?,
                    &Point3::from_homogeneous(other.transform? * ORIGIN.to_homogeneous())?,
                );

                Some(distance)
            })
            .collect::<Option<Vec<_>>>()
        else {
            bail!("Cannot calculate distance between every pair of Scanners");
        };

        distances
            .into_iter()
            .max()
            .context("Cannot find max distance between a pair of Scanners")
    }

    /// Receives a set of raw [Scanner]s and updates every [Scanner::transform] to the same basis.
    fn update_transformations(scanners: &mut [Scanner]) {
        // Set Scanner 0 as reference.
        if let Some(scanner_0) = scanners.get_mut(0) {
            scanner_0.transform = Some(IDENTITY);
        };

        // Get the transformation for every scanner based on some scanner that already has a
        // transformation.
        while !scanners.iter().all(|scanner| scanner.transform.is_some()) {
            let snapshot = scanners.to_owned();

            for (index, other) in snapshot.iter().enumerate() {
                if other.transform.is_some() {
                    continue;
                }

                for scanner in &snapshot {
                    if other == scanner || scanner.transform.is_none() {
                        continue;
                    }

                    if let Some(transformation) = find_transformation(scanner, other)
                        && let Some(basis) = scanner.transform
                        && let Some(other) = scanners.get_mut(index)
                    {
                        other.transform = Some(basis * transformation);
                    }
                }
            }
        }
    }

    const ORIGIN: Point3<i32> = point![0, 0, 0];

    const IDENTITY: Matrix4<i32> = matrix![
        1, 0, 0, 0;
        0, 1, 0, 0;
        0, 0, 1, 0;
        0, 0, 0, 1;
    ];

    const ROTATIONS: [Matrix4<i32>; 24] = [
        IDENTITY,
        matrix![
            0, -1, 0, 0;
            1, 0, 0, 0;
            0, 0, 1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            -1, 0, 0, 0;
            0, -1, 0, 0;
            0, 0, 1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 1, 0, 0;
            -1, 0, 0, 0;
            0, 0, 1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            -1, 0, 0, 0;
            0, 1, 0, 0;
            0, 0, -1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 1, 0, 0;
            1, 0, 0, 0;
            0, 0, -1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            1, 0, 0, 0;
            0, -1, 0, 0;
            0, 0, -1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, -1, 0, 0;
            -1, 0, 0, 0;
            0, 0, -1, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, 1, 0;
            0, 1, 0, 0;
            -1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, 1, 0;
            1, 0, 0, 0;
            0, 1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, 1, 0;
            0, -1, 0, 0;
            1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, 1, 0;
            -1, 0, 0, 0;
            0, -1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, -1, 0;
            0, 1, 0, 0;
            1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, -1, 0;
            -1, 0, 0, 0;
            0, 1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, -1, 0;
            0, -1, 0, 0;
            -1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 0, -1, 0;
            1, 0, 0, 0;
            0, -1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            1, 0, 0, 0;
            0, 0, 1, 0;
            0, -1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, -1, 0, 0;
            0, 0, 1, 0;
            -1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            -1, 0, 0, 0;
            0, 0, 1, 0;
            0, 1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 1, 0, 0;
            0, 0, 1, 0;
            1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            1, 0, 0, 0;
            0, 0, -1, 0;
            0, 1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, 1, 0, 0;
            0, 0, -1, 0;
            -1, 0, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            -1, 0, 0, 0;
            0, 0, -1, 0;
            0, -1, 0, 0;
            0, 0, 0, 1;
        ],
        matrix![
            0, -1, 0, 0;
            0, 0, -1, 0;
            1, 0, 0, 0;
            0, 0, 0, 1;
        ],
    ];

    #[derive(Clone, Copy, Eq)]
    struct UniqueBeaconDistance {
        distance_1: u32,
        distance_2: u32,
        beacon_a: Point3<i32>,
        beacon_b: Point3<i32>,
        beacon_c: Point3<i32>,
    }

    impl Ord for UniqueBeaconDistance {
        fn cmp(&self, other: &Self) -> Ordering {
            match self.distance_1.cmp(&other.distance_1) {
                Ordering::Equal => {}
                ord => return ord,
            }

            self.distance_2.cmp(&other.distance_2)
        }
    }

    impl PartialEq for UniqueBeaconDistance {
        fn eq(&self, other: &Self) -> bool {
            self.distance_1 == other.distance_1 && self.distance_2 == other.distance_2
        }
    }

    impl PartialOrd for UniqueBeaconDistance {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    #[derive(Clone, PartialEq)]
    struct Scanner {
        beacons: Vec<Point3<i32>>,
        transform: Option<Matrix4<i32>>,
        distances: Vec<UniqueBeaconDistance>,
    }

    impl std::str::FromStr for Scanner {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            if !s.starts_with("--- scanner ") {
                bail!("Invalid input: {}", s);
            }

            let beacons = s
                .lines()
                .skip(1)
                .map(Self::parse_beacon)
                .collect::<Result<Vec<_>>>()?;

            let distances = Self::find_unique_beacon_distances(&beacons);

            Ok(Self {
                beacons,
                transform: Default::default(),
                distances,
            })
        }
    }

    impl Scanner {
        fn parse_beacon(input: &str) -> Result<Point3<i32>> {
            let coords = input
                .split_terminator(',')
                .map(str::parse::<i32>)
                .collect::<Result<Vec<_>, _>>()?;
            if coords.len() != 3 {
                bail!("Invalid input: {}", input);
            }

            Ok(Point3::from_slice(&coords))
        }

        /// Finds all unique distances formed by a triplet of beacons.
        fn find_unique_beacon_distances(beacons: &[Point3<i32>]) -> Vec<UniqueBeaconDistance> {
            #[allow(clippy::type_complexity)]
            let mut raw_distances: HashMap<u32, Vec<(&Point3<i32>, &Point3<i32>)>> =
                Default::default();
            beacons
                .iter()
                .array_combinations()
                .for_each(|[beacon, other]| {
                    let distance = manhattan_distance(beacon, other);

                    raw_distances
                        .entry(distance)
                        .or_default()
                        .push((beacon, other));
                });

            let mut beacon_distances: HashMap<&Point3<i32>, Vec<(&Point3<i32>, u32)>> =
                Default::default();
            raw_distances
                .into_iter()
                .filter(|(_, v)| v.len() == 1)
                .for_each(|(distance, v)| {
                    let (beacon, other) = v[0];

                    beacon_distances
                        .entry(beacon)
                        .or_default()
                        .push((other, distance));
                    beacon_distances
                        .entry(other)
                        .or_default()
                        .push((beacon, distance));
                });

            let mut distances = beacon_distances
                .into_iter()
                .filter(|(_, v)| v.len() > 1)
                .flat_map(|(beacon, others)| {
                    others.into_iter().array_combinations().map(
                        |[(other_1, distance_1), (other_2, distance_2)]| {
                            if distance_1 < distance_2 {
                                UniqueBeaconDistance {
                                    distance_1,
                                    distance_2,
                                    beacon_a: *other_1,
                                    beacon_b: *beacon,
                                    beacon_c: *other_2,
                                }
                            } else {
                                UniqueBeaconDistance {
                                    distance_2,
                                    distance_1,
                                    beacon_a: *other_2,
                                    beacon_b: *beacon,
                                    beacon_c: *other_1,
                                }
                            }
                        },
                    )
                })
                .collect::<Vec<_>>();

            distances.sort_unstable();

            distances
        }
    }

    fn manhattan_distance(point: &Point3<i32>, other: &Point3<i32>) -> u32 {
        point.x.abs_diff(other.x) + point.y.abs_diff(other.y) + point.z.abs_diff(other.z)
    }

    fn parse_input_into_scanners(input: &str) -> Result<Vec<Scanner>> {
        input.split_terminator("\n\n").map(str::parse).collect()
    }

    /// Derives the transformation that converts the basis of `other` into that of `distance`.
    fn derive_transformation(
        distance: &UniqueBeaconDistance,
        other: &UniqueBeaconDistance,
    ) -> Option<Matrix4<i32>> {
        let distance_directional_vec_1 = (distance.beacon_b - distance.beacon_a).to_homogeneous();
        let distance_directional_vec_2 = (distance.beacon_c - distance.beacon_b).to_homogeneous();

        let other_directional_vec_1 = (other.beacon_b - other.beacon_a).to_homogeneous();
        let other_directional_vec_2 = (other.beacon_c - other.beacon_b).to_homogeneous();

        let rotation = *ROTATIONS.iter().find(|&m| {
            *m * other_directional_vec_1 == distance_directional_vec_1
                && *m * other_directional_vec_2 == distance_directional_vec_2
        })?;

        let mut translation_vec =
            distance.beacon_b.to_homogeneous() - rotation * other.beacon_b.to_homogeneous();
        translation_vec[(3, 0)] = 1;
        let mut translation = IDENTITY;
        translation.column_mut(3).copy_from(&translation_vec);

        Some(translation * rotation)
    }

    /// Finds the smallest pair between `distances` and `others` that match up.
    fn find_matching_distances<'a>(
        distances: &'a [UniqueBeaconDistance],
        others: &'a [UniqueBeaconDistance],
    ) -> Option<(&'a UniqueBeaconDistance, &'a UniqueBeaconDistance)> {
        let mut distances = distances.iter().peekable();
        let mut others = others.iter().peekable();

        while let Some(distance) = distances.peek()
            && let Some(other) = others.peek()
        {
            if distance == other {
                return Some((distance, other));
            }

            // Pop the current item.
            if distance < other {
                distances.next();
            } else {
                others.next();
            }
        }

        None
    }

    /// Finds the transformation that converts the basis of `other` into that of `scanner`.
    fn find_transformation(scanner: &Scanner, other: &Scanner) -> Option<Matrix4<i32>> {
        let (scanner_distance, other_distance) =
            find_matching_distances(&scanner.distances, &other.distances)?;

        derive_transformation(scanner_distance, other_distance)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "--- scanner 0 ---
404,-588,-901
528,-643,409
-838,591,734
390,-675,-793
-537,-823,-458
-485,-357,347
-345,-311,381
-661,-816,-575
-876,649,763
-618,-824,-621
553,345,-567
474,580,667
-447,-329,318
-584,868,-557
544,-627,-890
564,392,-477
455,729,728
-892,524,684
-689,845,-530
423,-701,434
7,-33,-71
630,319,-379
443,580,662
-789,900,-551
459,-707,401

--- scanner 1 ---
686,422,578
605,423,415
515,917,-361
-336,658,858
95,138,22
-476,619,847
-340,-569,-846
567,-361,727
-460,603,-452
669,-402,600
729,430,532
-500,-761,534
-322,571,750
-466,-666,-811
-429,-592,574
-355,545,-477
703,-491,-529
-328,-685,520
413,935,-424
-391,539,-444
586,-435,557
-364,-763,-893
807,-499,-711
755,-354,-619
553,889,-390

--- scanner 2 ---
649,640,665
682,-795,504
-784,533,-524
-644,584,-595
-588,-843,648
-30,6,44
-674,560,763
500,723,-460
609,671,-379
-555,-800,653
-675,-892,-343
697,-426,-610
578,704,681
493,664,-388
-671,-858,530
-667,343,800
571,-461,-707
-138,-166,112
-889,563,-600
646,-828,498
640,759,510
-630,509,768
-681,-892,-333
673,-379,-804
-742,-814,-386
577,-820,562

--- scanner 3 ---
-589,542,597
605,-692,669
-500,565,-823
-660,373,557
-458,-679,-417
-488,449,543
-626,468,-788
338,-750,-386
528,-832,-391
562,-778,733
-938,-730,414
543,643,-506
-524,371,-870
407,773,750
-104,29,83
378,-903,-323
-778,-728,485
426,699,580
-438,-605,-362
-469,-447,-387
509,732,623
647,635,-688
-868,-804,481
614,-800,639
595,780,-596

--- scanner 4 ---
727,592,562
-293,-554,779
441,611,-461
-714,465,-776
-743,427,-804
-660,-479,-426
832,-632,460
927,-485,-438
408,393,-506
466,436,-512
110,16,151
-258,-428,682
-393,719,612
-211,-452,876
808,-476,-593
-575,615,604
-485,667,467
-680,325,-822
-627,-443,-432
872,-547,-609
833,512,582
807,604,487
839,-516,451
891,-625,532
-652,-548,-490
30,-46,-14
";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 79);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), 3621);
        }
    }
}
