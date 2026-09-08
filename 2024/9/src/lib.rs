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

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<usize> {
        let disk_map = parse_input_into_disk_map(input)?;

        let mut disk = convert_disk_map_to_disk(&disk_map);

        defrag_disk_by_blocks(&mut disk);

        Ok(checksum(&disk))
    }

    pub(super) fn part_2(input: &str) -> Result<usize> {
        let mut disk_map = parse_input_into_disk_map(input)?;

        defrag_disk_map_by_files(&mut disk_map);

        let disk = convert_disk_map_to_disk(&disk_map);

        Ok(checksum(&disk))
    }

    #[derive(Clone, Copy)]
    enum ContiguousBlocks {
        /// (file_id, file_size)
        Used(usize, u32),

        /// (free_space)
        Free(u32),
    }

    /// A list of alternating files and free space.
    ///
    /// For the sake of consistency and ease of use, this list always starts with a file and ends
    /// with a free space (which may be empty). Hence, the length of the [DiskMap] is always an even
    /// number.
    type DiskMap = Vec<ContiguousBlocks>;

    /// [file_id]
    type Disk = Vec<Option<usize>>;

    fn parse_input_into_disk_map(input: &str) -> Result<DiskMap> {
        input
            .char_indices()
            .map(|(index, ch)| {
                let Some(size) = ch.to_digit(10) else {
                    bail!("Cannot convert to size: {}", ch);
                };

                if index & 1 == 0 {
                    Ok(ContiguousBlocks::Used(index / 2, size))
                } else {
                    Ok(ContiguousBlocks::Free(size))
                }
            })
            .collect::<Result<Vec<_>>>()
            .map(|mut v| {
                if v.len() & 1 == 1 {
                    v.push(ContiguousBlocks::Free(0));
                }

                v
            })
    }

    fn convert_disk_map_to_disk(disk_map: &DiskMap) -> Disk {
        disk_map
            .iter()
            .flat_map(|block| match block {
                ContiguousBlocks::Used(file_id, file_size) => {
                    vec![Some(*file_id); *file_size as usize]
                }
                ContiguousBlocks::Free(free_space) => vec![None; *free_space as usize],
            })
            .collect()
    }

    fn defrag_disk_by_blocks(disk: &mut Disk) {
        if disk.len() <= 1 {
            return;
        }

        let mut fwd_index = 0;
        let mut rev_index = disk.len() - 1;

        loop {
            // Find the next empty block at the front.
            while disk[fwd_index].is_some() {
                if fwd_index == disk.len() - 1 {
                    return;
                }

                fwd_index += 1;
            }

            // Find the next occupied block at the back.
            while disk[rev_index].is_none() {
                if rev_index == 0 {
                    return;
                }

                rev_index -= 1;
            }

            if fwd_index >= rev_index {
                return;
            }

            disk.swap(fwd_index, rev_index);
        }
    }

    fn checksum(disk: &Disk) -> usize {
        disk.iter()
            .enumerate()
            .map(|(index, block)| {
                if let Some(file_id) = block {
                    index * file_id
                } else {
                    0
                }
            })
            .sum()
    }

    fn defrag_disk_map_by_files(disk_map: &mut DiskMap) {
        // Final disk map must still alternate between file and free space. Therefore, when moving a
        // file into a large-enough free space at the front:
        //  i. at the new file position, replace the original free space with:
        //    a. an empty free space;
        //    b. the file;
        //    c. the remaining free space.
        // ii. at the original file position, remove the file itself, and combine the free spaces
        //    just before and after the file.
        //
        // Note also that each file can only be processed (whether moved or not) exactly once,
        // ignoring any later opportunity.

        let mut processed = HashSet::new();

        loop {
            let snapshot = disk_map.clone();

            // Find next file to process.
            if let Some(file_index) = snapshot.iter().rposition(|blocks| {
                matches!(
                    blocks,
                    ContiguousBlocks::Used(file_id, _) if !processed.contains(file_id)
                )
            }) {
                if file_index == 0 {
                    return;
                }

                if let Some(ContiguousBlocks::Used(file_id, file_size)) = snapshot.get(file_index) {
                    // Find a free space that can contain the whole file.
                    if let Some(free_space_index) = snapshot.iter().position(|blocks| {
                        matches!(
                            blocks,
                            ContiguousBlocks::Free(free_space) if free_space >= file_size
                        )
                    }) {
                        // Only allowed to move forward.
                        if free_space_index >= file_index {
                            processed.insert(*file_id);

                            continue;
                        }

                        // Handle original site.
                        if let Some(ContiguousBlocks::Free(free_space_after)) =
                            snapshot.get(file_index + 1)
                            && let Some(ContiguousBlocks::Free(free_space)) =
                                disk_map.get_mut(file_index - 1)
                        {
                            *free_space += file_size + free_space_after;
                        }
                        let file = disk_map.remove(file_index);
                        disk_map.remove(file_index);

                        // Handle new site.
                        if let Some(ContiguousBlocks::Free(free_space)) =
                            disk_map.get_mut(free_space_index)
                        {
                            *free_space -= file_size;
                        }
                        disk_map.insert(free_space_index, file);
                        disk_map.insert(free_space_index, ContiguousBlocks::Free(0));
                    }

                    processed.insert(*file_id);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1() {
            assert_eq!(part_1("2333133121414131402").unwrap(), 1928);
        }

        #[test]
        fn example_2() {
            assert_eq!(part_2("2333133121414131402").unwrap(), 2858);
        }
    }
}
