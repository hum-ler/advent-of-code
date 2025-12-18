use anyhow::{Result, anyhow, bail};

use std::collections::HashSet;

/// Maps [Field] *names* to the correct col on a [Ticket].
pub(crate) struct Mapper<'a> {
    /// Field names that have been mapped to a col.
    ///
    /// [col => name_of_claimed_field]
    claims: Vec<Option<&'a str>>,

    /// Fields names that have been rejected for a col i.e. the col cannot be mapped to that field.
    ///
    /// [col => {name_of_rejected_field}]
    rejections: Vec<HashSet<&'a str>>,

    /// Fields names that have yet to be mapped to a col.
    ///
    /// {name_of_unmapped_field}
    unmapped: HashSet<&'a str>,
}

impl<'a> Mapper<'a> {
    /// Creates a new mapper using all the field names that needs to be mapped.
    ///
    /// The num of cols is deduced from the len of field_names.
    pub(crate) fn new(field_names: HashSet<&'a str>) -> Self {
        Self {
            claims: vec![None; field_names.len()],
            rejections: vec![HashSet::new(); field_names.len()],
            unmapped: field_names,
        }
    }

    /// Gets the complete col-field_name mapping.
    ///
    /// Return None if the mapping process is inconclusive / incomplete.
    pub(crate) fn get(&self) -> Option<Vec<&'a str>> {
        self.claims.iter().copied().collect()
    }

    /// Checks whether the col is already mapped.
    pub(crate) fn col_is_claimed(&self, col: usize) -> bool {
        self.claims.get(col).is_some_and(Option::is_some)
    }

    /// Checks whether the field is already mapped.
    pub(crate) fn field_is_claimed(&self, field_name: &str) -> bool {
        !self.unmapped.contains(&field_name)
    }

    /// Checks whether the field is rejected for the col.
    pub(crate) fn field_is_rejected(&self, col: usize, field_name: &str) -> bool {
        self.rejections
            .get(col)
            .is_some_and(|col_rejections| col_rejections.contains(&field_name))
    }

    /// Confirms the mapping of the given field to the col.
    pub(crate) fn claim(&mut self, col: usize, field_name: &'a str) -> Result<()> {
        // Check whether mapping already exists, or if an illegal remapping is requested.
        if self.col_is_claimed(col) || self.field_is_claimed(field_name) {
            return if self.claims[col] == Some(field_name) {
                Ok(())
            } else {
                Err(anyhow!("Attempt to remap claimed col or field"))
            };
        }

        let Some(claim) = self.claims.get_mut(col) else {
            bail!("Cannot get claim for writing");
        };

        *claim = Some(field_name);

        self.unmapped.remove(&field_name);

        // Claiming a field for a col => rejecting it for all other cols.
        self.rejections
            .iter_mut()
            .enumerate()
            .for_each(|(index, col_rejections)| {
                if index != col {
                    col_rejections.insert(field_name);
                }
            });

        self.map_by_elimination()
    }

    /// Confirms that the given field *cannot* be mapped to the col.
    pub(crate) fn reject(&mut self, col: usize, field_name: &'a str) -> Result<()> {
        // Check whether the field we are trying to reject is actually the claimed field.
        if self.col_is_claimed(col) && self.claims[col] == Some(field_name) {
            bail!("Attempt to reject claim");
        }

        let Some(col_rejections) = self.rejections.get_mut(col) else {
            bail!("Cannot extract col rejections for writing");
        };

        col_rejections.insert(field_name);

        self.map_by_elimination()
    }

    /// Checks for any col that can be mapped to a particular field because all the other
    /// possibilities have been eliminated through rejections.
    fn map_by_elimination(&mut self) -> Result<()> {
        let count = self.claims.len();

        // Process only the first col found because ...
        if let Some(index) = (0..count).into_iter().find(|index| {
            self.claims[*index].is_none() && self.rejections[*index].len() + 1 == count
        }) {
            // Get the last remaining possibility.
            let remainder = &self.unmapped - &self.rejections[index];
            let Some(field_name) = remainder.into_iter().next() else {
                bail!("Cannot extract remainder field name");
            };

            // ... Self::claim() will call this fn recursively.
            return self.claim(index, field_name);
        }

        Ok(())
    }
}
