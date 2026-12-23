//! `Places`: the places a foreign global exists in, one place marker or a tuple of two to four different ones
//! (0.2.0 Phase C, census mechanism D).
//!
//! `ForeignGlobal<T, P>` takes its places as the type `P`, where before 0.2.0 each constructor took a list of
//! environments. `P` is one place marker (`InPage`) or a tuple of different ones (`(InPage, InContentScript)`); a
//! tuple that names one place twice is not `Places`, through `Distinct`. The trait is sealed by its supertrait
//! `PlacesSeal`, which lives in a `pub(crate)` module and gives the declaration its environments, so no type
//! outside this crate is a foreign global's places. Each implementation carries `#[diagnostic::do_not_recommend]`,
//! so a refusal names the places the author wrote rather than listing this crate's implementations.
//!
//! Revision History
//! - 2026-12-22T02:17:08Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// The places a foreign global exists in.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not the places of a foreign global",
  label = "not a place marker or a tuple of different ones",
  note = "a foreign global's places are one place marker (`InPage`) or a tuple of two to four different ones (`(InPage, InContentScript)`)"
)]
pub trait Places: crate::rust::places_seal::PlacesSeal {}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::place_environment::PlaceEnvironment> Places for A {}

#[diagnostic::do_not_recommend]
impl<A: crate::rust::distinct::Distinct<B>, B: crate::rust::place_environment::PlaceEnvironment>
  Places for (A, B)
{
}

#[diagnostic::do_not_recommend]
impl<A, B, C> Places for (A, B, C)
where
  A: crate::rust::distinct::Distinct<B> + crate::rust::distinct::Distinct<C>,
  B: crate::rust::distinct::Distinct<C>,
  C: crate::rust::place_environment::PlaceEnvironment,
{
}

#[diagnostic::do_not_recommend]
impl<A, B, C, D> Places for (A, B, C, D)
where
  A: crate::rust::distinct::Distinct<B>
    + crate::rust::distinct::Distinct<C>
    + crate::rust::distinct::Distinct<D>,
  B: crate::rust::distinct::Distinct<C> + crate::rust::distinct::Distinct<D>,
  C: crate::rust::distinct::Distinct<D>,
  D: crate::rust::place_environment::PlaceEnvironment,
{
}
