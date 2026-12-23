//! `Includes<At, I>`: a foreign global's places include the place a block runs at (0.2.0 Phase C, census
//! mechanism D).
//!
//! `Block::foreign_read` and every `Block::foreign_call*` require `P: Includes<At, I>` of a `ForeignGlobal<T, P>`,
//! so reading or calling a foreign global in a place its type does not name is a compile error, where before 0.2.0 it
//! was `BuildError::ForeignGlobal` when the script was built. `I` is a `PlaceIndex`, the position of `At` in a
//! tuple of places, so the implementations for one tuple never overlap; an author never writes it, Rust infers it.
//! The trait is sealed by `IncludesSeal`, in a `pub(crate)` module. Each implementation carries
//! `#[diagnostic::do_not_recommend]`, so a refusal reads the message below rather than a list of implementations.
//!
//! Revision History
//! - 2026-12-22T02:17:08Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// The places `Self` include the place `At`, at index `I`.
#[diagnostic::on_unimplemented(
  message = "this foreign global was not declared for `{At}`",
  label = "its places, `{Self}`, do not include `{At}`",
  note = "a foreign global is read and called only in the places its type names: name `{At}` among them if the host supplies the global there"
)]
pub trait Includes<At, I>:
  crate::rust::places::Places + crate::rust::includes_seal::IncludesSeal<At, I>
{
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place_environment::PlaceEnvironment>
  Includes<A, crate::rust::place_index::PlaceIndex<0>> for A
{
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place::Place, B: crate::rust::place::Place>
  Includes<A, crate::rust::place_index::PlaceIndex<0>> for (A, B)
where
  (A, B): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place::Place, B: crate::rust::place::Place>
  Includes<B, crate::rust::place_index::PlaceIndex<1>> for (A, B)
where
  (A, B): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place::Place, B: crate::rust::place::Place, C: crate::rust::place::Place>
  Includes<A, crate::rust::place_index::PlaceIndex<0>> for (A, B, C)
where
  (A, B, C): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place::Place, B: crate::rust::place::Place, C: crate::rust::place::Place>
  Includes<B, crate::rust::place_index::PlaceIndex<1>> for (A, B, C)
where
  (A, B, C): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place::Place, B: crate::rust::place::Place, C: crate::rust::place::Place>
  Includes<C, crate::rust::place_index::PlaceIndex<2>> for (A, B, C)
where
  (A, B, C): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<
  A: crate::rust::place::Place,
  B: crate::rust::place::Place,
  C: crate::rust::place::Place,
  D: crate::rust::place::Place,
> Includes<A, crate::rust::place_index::PlaceIndex<0>> for (A, B, C, D)
where
  (A, B, C, D): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<
  A: crate::rust::place::Place,
  B: crate::rust::place::Place,
  C: crate::rust::place::Place,
  D: crate::rust::place::Place,
> Includes<B, crate::rust::place_index::PlaceIndex<1>> for (A, B, C, D)
where
  (A, B, C, D): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<
  A: crate::rust::place::Place,
  B: crate::rust::place::Place,
  C: crate::rust::place::Place,
  D: crate::rust::place::Place,
> Includes<C, crate::rust::place_index::PlaceIndex<2>> for (A, B, C, D)
where
  (A, B, C, D): crate::rust::places::Places,
{
}

#[diagnostic::do_not_recommend]
impl<
  A: crate::rust::place::Place,
  B: crate::rust::place::Place,
  C: crate::rust::place::Place,
  D: crate::rust::place::Place,
> Includes<D, crate::rust::place_index::PlaceIndex<3>> for (A, B, C, D)
where
  (A, B, C, D): crate::rust::places::Places,
{
}
