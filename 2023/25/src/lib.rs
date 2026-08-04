use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

mod solution {
    use std::collections::HashMap;

    use anyhow::{Result, bail};
    use itertools::Itertools;
    use nalgebra::DMatrix;

    pub(super) fn part_1(input: &str) -> Result<usize> {
        // See
        // https://en.wikipedia.org/wiki/Graph_partition#Spectral_partitioning_and_spectral_bisection.
        //
        // We are just going to assume that the minimum number of cuts required is exactly 3.

        let connections = parse_input_into_connections(input)?;
        let order = connections.keys().copied().collect::<Vec<_>>();

        let adjacency_matrix = adjacency_matrix(&connections, &order);
        let degree_matrix = degree_matrix(&connections, &order);

        let laplacian_matrix = degree_matrix - adjacency_matrix;
        let eigen_decomposite = laplacian_matrix.symmetric_eigen();

        let Some((pivot, _)) = eigen_decomposite
            .eigenvalues
            .iter()
            .enumerate()
            .sorted_by(|a, b| a.1.total_cmp(b.1))
            .nth(1)
        else {
            bail!("Cannot get position of 2nd smallest eigen value");
        };

        let partition_size = eigen_decomposite
            .eigenvectors
            .column(pivot)
            .into_iter()
            .filter(|f| f.is_sign_negative())
            .count();

        Ok((order.len() - partition_size) * partition_size)
    }

    fn parse_input_into_connections(input: &str) -> Result<HashMap<&str, Vec<&str>>> {
        let mut connections: HashMap<&str, Vec<&str>> = Default::default();

        for line in input.lines() {
            let Some((component, others)) = line.split_once(": ") else {
                bail!("Cannot split input into component and others: {}", line);
            };

            for other in others.split_whitespace() {
                connections.entry(component).or_default().push(other);
                connections.entry(other).or_default().push(component);
            }
        }

        Ok(connections)
    }

    fn adjacency_matrix(connections: &HashMap<&str, Vec<&str>>, order: &[&str]) -> DMatrix<f64> {
        let data = (0..order.len())
            .cartesian_product(0..order.len())
            .map(|(i, j)| connections[order[i]].contains(&order[j]) as u8 as f64)
            .collect::<Vec<_>>();

        DMatrix::from_column_slice(order.len(), order.len(), &data)
    }

    fn degree_matrix(connections: &HashMap<&str, Vec<&str>>, order: &[&str]) -> DMatrix<f64> {
        let mut matrix = DMatrix::identity(order.len(), order.len());

        for (index, component) in order.iter().enumerate() {
            matrix[(index, index)] = connections[component].len() as f64;
        }

        matrix
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            let input = "jqt: rhn xhk nvd
rsh: frs pzl lsr
xhk: hfx
cmg: qnr nvd lhk bvb
rhn: xhk bvb hfx
bvb: xhk hfx
pzl: lsr hfx nvd
qnr: nvd
ntq: jqt hfx bvb xhk
nvd: lhk
lsr: lhk
rzs: qnr cmg lsr rsh
frs: qnr lhk lsr";

            assert_eq!(part_1(input).unwrap(), 54);
        }
    }
}
