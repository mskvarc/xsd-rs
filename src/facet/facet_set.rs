//! A set of facets.

use crate::facet::FacetKind;

/// Some of the fourteen facets.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FacetSet(u16);

impl FacetSet {
    /// No facet.
    pub(crate) const NONE: FacetSet = FacetSet(0);

    /// The set with this facet.
    pub(crate) const fn with(self, facet: FacetKind) -> FacetSet {
        FacetSet(self.0 | FacetSet::bit(facet))
    }

    /// The set without this facet.
    pub(super) const fn without(self, facet: FacetKind) -> FacetSet {
        FacetSet(self.0 & !FacetSet::bit(facet))
    }

    /// Whether the facet is in the set.
    pub(super) const fn contains(self, facet: FacetKind) -> bool {
        self.0 & FacetSet::bit(facet) != 0
    }

    /// The bit that stands for a facet.
    const fn bit(facet: FacetKind) -> u16 {
        1 << facet as u16
    }
}
