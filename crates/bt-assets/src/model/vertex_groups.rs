//! The vertex-group section of a model.
//!
//! Ported from `overlays/db/id.c` (the overlay `dbid`, 4 functions). The only
//! caller is `gl/idmake`, which builds the groups of the map-mesh effects
//! from it (ARCHITECTURE Q-5).
//!
//! # What the original does
//!
//! The section starts with a halfword that counts the groups. Each group is a
//! record of two halfwords, an id and an index count, and then that many
//! halfword vertex indices. The functions find a group by id (returning the
//! address of its record), count its runs of consecutive indices, add up the
//! index counts of all groups, and test whether a vertex index is in a group.
//!
//! # Shape of the port
//!
//! [`VertexGroups`] is parsed from the section's bytes into one
//! [`VertexGroup`] per record, which keeps the byte offset of its record
//! (the original returns the record's address).
//!
//! # Equivalence decisions
//!
//! * **Comparisons are in `int`.** A group id and an index are halfwords, the
//!   argument an `int`, so `id` is compared as the full word: an id outside
//!   the halfword range finds nothing. The index test compares a signed index
//!   with an unsigned vertex number, so an index with the top bit set never
//!   equals a vertex number.
//! * **Negative counts.** The original advances by the count as read, so a
//!   negative count moves backwards. [`VertexGroups::parse`] refuses it
//!   ([`ModelError::NegativeCount`]); no model of the ROM has one.
//! * **An empty group still has one run.** The run count is the number of
//!   breaks plus one, also for a group without indices.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/model.md`.

use super::{ModelError, be_i16};

/// One group: an id and the vertex indices that belong to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VertexGroup {
    /// The group's id.
    pub id: i16,
    /// The vertex indices, in the file's order.
    pub indices: Vec<i16>,
    /// Where the group's record starts in the section.
    pub offset: u32,
}

/// A model's vertex-group section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VertexGroups {
    groups: Vec<VertexGroup>,
}

impl VertexGroups {
    /// Reads the groups from the bytes that start at the section. The bytes
    /// may continue past it.
    ///
    /// # Errors
    ///
    /// If a count is negative, or the bytes end before a record does.
    pub fn parse(bytes: &[u8]) -> Result<VertexGroups, ModelError> {
        let too_short = |needed: usize| ModelError::TooShort {
            needed,
            available: bytes.len(),
        };
        if bytes.len() < 2 {
            return Err(too_short(2));
        }
        let group_count =
            usize::try_from(be_i16(bytes, 0)).map_err(|_| ModelError::NegativeCount)?;
        let mut groups = Vec::with_capacity(group_count);
        let mut at = 2;
        for _ in 0..group_count {
            if bytes.len() < at + 4 {
                return Err(too_short(at + 4));
            }
            let count =
                usize::try_from(be_i16(bytes, at + 2)).map_err(|_| ModelError::NegativeCount)?;
            let end = at + 4 + count * 2;
            if bytes.len() < end {
                return Err(too_short(end));
            }
            groups.push(VertexGroup {
                id: be_i16(bytes, at),
                indices: (0..count).map(|i| be_i16(bytes, at + 4 + i * 2)).collect(),
                offset: at as u32,
            });
            at = end;
        }
        Ok(VertexGroups { groups })
    }

    /// The groups, in the file's order.
    pub fn groups(&self) -> &[VertexGroup] {
        &self.groups
    }

    /// The first group with the id `id` (`dbid_entrypoint_2` returns the
    /// address of its record, see [`VertexGroup::offset`]).
    #[doc(alias = "dbid_entrypoint_2")]
    pub fn find_group(&self, id: i32) -> Option<&VertexGroup> {
        self.groups.iter().find(|group| i32::from(group.id) == id)
    }

    /// The number of runs of consecutive indices in the group `id`: the
    /// breaks where an index is not the previous one plus one, plus one; 0 if
    /// there is no such group.
    #[doc(alias = "dbid_entrypoint_0")]
    pub fn run_count(&self, id: i32) -> i32 {
        match self.find_group(id) {
            None => 0,
            Some(group) => {
                let breaks = group
                    .indices
                    .windows(2)
                    .filter(|pair| i32::from(pair[1]) != i32::from(pair[0]) + 1)
                    .count();
                breaks as i32 + 1
            }
        }
    }

    /// The number of indices in all groups together (`int`).
    #[doc(alias = "dbid_entrypoint_1")]
    pub fn total_index_count(&self) -> i32 {
        self.groups.iter().fold(0i32, |total, group| {
            total.wrapping_add(group.indices.len() as i32)
        })
    }

    /// Whether the vertex number `vertex` is among the indices of the group
    /// `id`.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "dbid_entrypoint_3")]
    pub fn contains_vertex(&self, id: i32, vertex: u16) -> bool {
        self.find_group(id).is_some_and(|group| {
            group
                .indices
                .iter()
                .any(|&index| i32::from(index) == i32::from(vertex))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(groups: &[(i16, &[i16])]) -> Vec<u8> {
        let mut bytes = (groups.len() as i16).to_be_bytes().to_vec();
        for (id, indices) in groups {
            bytes.extend_from_slice(&id.to_be_bytes());
            bytes.extend_from_slice(&(indices.len() as i16).to_be_bytes());
            for i in *indices {
                bytes.extend_from_slice(&i.to_be_bytes());
            }
        }
        bytes
    }

    #[test]
    fn counts_runs_and_indices() {
        let bytes = section(&[(4, &[1, 2, 3, 9, 10, 20]), (6, &[]), (8, &[5])]);
        let groups = VertexGroups::parse(&bytes).unwrap();
        assert_eq!(groups.run_count(4), 3);
        assert_eq!(groups.run_count(6), 1);
        assert_eq!(groups.run_count(8), 1);
        assert_eq!(groups.run_count(7), 0);
        assert_eq!(groups.total_index_count(), 7);
        assert_eq!(groups.find_group(6).map(|g| g.offset), Some(2 + 4 + 12));
        assert!(groups.contains_vertex(4, 10));
        assert!(!groups.contains_vertex(4, 11));
        assert!(!groups.contains_vertex(7, 10));
    }

    #[test]
    fn negative_index_never_equals_a_vertex() {
        let groups = VertexGroups::parse(&section(&[(1, &[-1])])).unwrap();
        assert!(!groups.contains_vertex(1, 0xFFFF));
    }

    #[test]
    fn malformed_sections_are_refused() {
        assert!(VertexGroups::parse(&[0]).is_err());
        let mut bytes = section(&[(1, &[1, 2])]);
        bytes.pop();
        assert!(VertexGroups::parse(&bytes).is_err());
        let mut bytes = section(&[(1, &[1, 2])]);
        bytes[4..6].copy_from_slice(&(-1i16).to_be_bytes());
        assert_eq!(VertexGroups::parse(&bytes), Err(ModelError::NegativeCount));
    }
}
