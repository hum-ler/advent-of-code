use std::collections::VecDeque;

use anyhow::{Result, anyhow};

/// Processes the given circular list using the "Knot Hash" method.
///
/// list is always returned with index 0 being next "current pos". start_ptr is updated to the
/// virtual location of the head of the circular list. skip is incremented by 1.
///
/// list.len() must be >= 2. All elements in lengths must be <= list.len().
pub fn process_circular_list<T>(
    list: &mut VecDeque<T>,
    start_ptr: &mut usize,
    skip: &mut usize,
    lengths: &[usize],
) -> Result<()> {
    let len = list.len();
    if len < 2 {
        return Err(anyhow!("List len is too short: {}", len));
    }

    for length in lengths {
        if *length > len {
            return Err(anyhow!("Length is too long: {}", length));
        }

        // Manage the list by:
        //   (i) draining length at the front;
        //  (ii) reversing the drained elements;
        // (iii) attach the reversed elements to the back;
        //  (iv) rotate by skip.
        let reversed = list.drain(..length).rev().collect::<Vec<_>>();
        list.extend(reversed);
        list.rotate_left(*skip % len);

        // Maintain start_ptr by substracting skip + length.
        let left_shift = (*skip + length) % len;
        *start_ptr = if *start_ptr < left_shift {
            len + *start_ptr - left_shift
        } else {
            *start_ptr - left_shift
        };

        // Update skip.
        *skip += 1;
    }

    Ok(())
}

/// Calculates the "Knot Hash" for an input string.
///
/// Returns a 32-char lowercase hexadecimal String.
pub fn knot_hash(input: &str) -> Result<String> {
    if !input.is_ascii() {
        return Err(anyhow!("Invalid input (not ASCII): {}", input));
    }

    let mut lengths = input.bytes().map(|byte| byte as usize).collect::<Vec<_>>();
    lengths.extend([17, 31, 73, 47, 23]);

    let mut list = VecDeque::from_iter(0..=255);
    let mut start_ptr = 0;
    let mut skip = 0;
    for _ in 0..64 {
        process_circular_list(&mut list, &mut start_ptr, &mut skip, &lengths)?;
    }

    // Rotate to the "start" of the list.
    list.rotate_left(start_ptr);

    // XOR groups of 16 bytes and print out as hex.
    Vec::from(list)
        .chunks(16)
        .map(|chunk| {
            chunk
                .iter()
                .copied()
                .reduce(|acc, byte| acc ^ byte) // XOR 16 bytes into 1
                .map(|byte| format!("{:02x}", byte)) // print 0-padded hex
                .ok_or(anyhow!("Cannot XOR 16-byte chunk: {:?}", chunk))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_knot_hash() {
        assert_eq!(knot_hash("").unwrap(), "a2582a3a0e66e6e86e3812dcb672a272");
        assert_eq!(
            knot_hash("AoC 2017").unwrap(),
            "33efeb34ea91902bb2f59c9920caa6cd"
        );
        assert_eq!(
            knot_hash("1,2,3").unwrap(),
            "3efbe78a8d82f29979031a4aa0b16a9d"
        );
        assert_eq!(
            knot_hash("1,2,4").unwrap(),
            "63960835bcdc130f0b66d7ff4f6a5a8e"
        );
    }
}
