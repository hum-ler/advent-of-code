use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::collections::{HashMap, HashSet};

    use anyhow::{Result, anyhow, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let connections = parse_input_into_connections(input)?;

        let t_cliques_3 = connections
            .keys()
            .filter(|computer| computer.starts_with('t'))
            .map(|computer| find_clique_3(computer, &connections))
            .collect::<Result<Vec<_>>>()?;

        let t_cliques_3 = t_cliques_3.into_iter().flatten().collect::<HashSet<_>>();

        Ok(t_cliques_3.len())
    }

    pub(super) fn part_2(input: &str) -> Result<String> {
        // See https://en.wikipedia.org/wiki/Bron–Kerbosch_algorithm#With_pivoting.

        let connections = parse_input_into_connections(input)?;

        let p = connections.keys().copied().collect::<HashSet<_>>();
        let mut maximum_clique = Default::default();

        find_maximum_clique(
            Default::default(),
            p,
            Default::default(),
            &connections,
            &mut maximum_clique,
        )?;

        let mut maximum_clique = maximum_clique.into_iter().collect::<Vec<_>>();
        maximum_clique.sort_unstable();

        Ok(maximum_clique.join(","))
    }

    fn parse_input_into_connections(input: &str) -> Result<HashMap<&str, HashSet<&str>>> {
        let mut connections: HashMap<&str, HashSet<&str>> = Default::default();

        for line in input.lines() {
            let Some((computer, other)) = line.split_once('-') else {
                bail!("Cannot split input into computer and other: {}", line);
            };

            connections.entry(computer).or_default().insert(other);
            connections.entry(other).or_default().insert(computer);
        }

        Ok(connections)
    }

    type Clique3<'a> = [&'a str; 3];

    fn find_clique_3<'a>(
        seed: &'a str,
        connections: &HashMap<&'a str, HashSet<&'a str>>,
    ) -> Result<Vec<Clique3<'a>>> {
        let Some(seed_connections) = connections.get(seed) else {
            bail!("Cannot get connections: {}", seed);
        };

        let mut cliques_3 = Vec::new();

        for computer in seed_connections {
            let Some(computer_connections) = connections.get(computer) else {
                bail!("Cannot get connections: {}", computer);
            };

            for intersection in seed_connections & computer_connections {
                let mut clique = vec![seed, *computer, intersection];

                // Sort the triplet for uniqueness check later.
                clique.sort_unstable();
                let clique = clique
                    .try_into()
                    .map_err(|v| anyhow!("Cannot convert Vec to array: {:?}", v))?;

                cliques_3.push(clique);
            }
        }

        Ok(cliques_3)
    }

    /// Finds the maximum (not just maximal) clique using the Bron-Kerborsh algorithm with pivoting.
    fn find_maximum_clique<'a>(
        r: HashSet<&'a str>,
        mut p: HashSet<&'a str>,
        mut x: HashSet<&'a str>,
        connections: &HashMap<&'a str, HashSet<&'a str>>,
        maximum_clique: &mut HashSet<&'a str>,
    ) -> Result<()> {
        if p.is_empty() && x.is_empty() {
            if r.len() > maximum_clique.len() {
                *maximum_clique = r;
            }

            return Ok(());
        }

        // Assume there is just one maximum clique.
        if r.len() + p.len() <= maximum_clique.len() {
            return Ok(());
        }

        // Pick the pivot.
        let mut candidates = (&p | &x).into_iter().collect::<Vec<_>>();
        candidates.sort_unstable_by_key(|candidate| {
            connections.get(candidate).map_or_default(HashSet::len)
        });
        let Some(u) = candidates.pop() else {
            bail!("Cannot pick a suitable pivot");
        };
        let Some(n_u) = connections.get(&u) else {
            bail!("Cannot get connections: {}", u);
        };

        for v in &p - n_u {
            let Some(n_v) = connections.get(v) else {
                bail!("Cannot get connections: {}", v);
            };

            let mut r = r.clone();
            r.insert(v);

            find_maximum_clique(r, &p & n_v, &x & n_v, connections, maximum_clique)?;

            p.remove(v);
            x.insert(v);
        }

        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const INPUT: &str = "kh-tc
qp-kh
de-cg
ka-co
yn-aq
qp-ub
cg-tb
vc-aq
tb-ka
wh-tc
yn-cg
kh-ub
ta-co
de-co
tc-td
tb-wq
wh-td
ta-ka
td-qp
aq-cg
wq-ub
ub-vc
de-ta
wq-aq
wq-vc
wh-yn
ka-de
kh-ta
co-tc
wh-qp
tb-vc
td-yn";

        #[test]
        fn example_1() {
            assert_eq!(part_1(INPUT).unwrap(), 7);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2(INPUT).unwrap(), "co,de,ka,ta");
        }
    }
}
