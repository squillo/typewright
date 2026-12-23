//! The seal behind `Includes`.
//!
//! `Includes` has this trait as a supertrait and its module is `pub(crate)`, as `place_seal` is for `Place`, so
//! no implementation outside this crate can claim a foreign global's places include a place they do not name.
//!
//! Revision History
//! - 2026-12-22T02:17:08Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// Implemented for any places, a place, and an index; `Includes` narrows it to the pairs that hold.
pub trait IncludesSeal<At, I> {}

impl<P, At: crate::rust::place::Place, const N: usize>
  IncludesSeal<At, crate::rust::place_index::PlaceIndex<N>> for P
{
}
