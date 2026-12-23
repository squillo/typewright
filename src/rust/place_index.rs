//! `PlaceIndex<N>`: where a place stands among a foreign global's places (0.2.0 Phase C, census mechanism D).
//!
//! `Includes<At, I>` takes it as `I`, so the place a block runs at is found in a tuple of places at index `N`
//! without two implementations overlapping. An author never writes it: `Block::foreign_read` and the
//! `Block::foreign_call*` methods take `I` as a type parameter Rust infers. It has no values.
//!
//! Revision History
//! - 2026-12-22T02:17:08Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// The index of a place among a foreign global's places.
#[derive(Debug)]
pub enum PlaceIndex<const N: usize> {}
