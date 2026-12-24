//! `PlacesAdmit<T>`: a foreign global's places admit its type `T` (0.2.0 Phase C, census mechanisms C and D).
//!
//! Every `ForeignGlobal` constructor asks it of the global's places `P`, on the constructor, so a global whose type
//! cannot be named where it is declared does not compile. A place with the DOM (`InPage`, `InContentScript`) admits
//! an `Ambient` type, one that names no decoded record; a place with none (`InServiceWorker`, `InWorker`) admits an
//! `Ambient` type that is also `WithoutDom`, asked in that order so a decoded record is refused as one in a worker
//! too. A tuple of places admits `T` when each of its places does, so the refusal names the place that does not.
//! Each place marker implements it in its own file; the tuples are here. The trait is sealed by `PlacesSeal`.
//!
//! The constructors used to audit the annotation in each environment when the script was built and refuse a DOM type
//! as `BuildError::ForeignAnnotation`, and a decoded record as `BuildError::Data`. Both checks stay, the backstop of
//! a state record or a module contract whose carrier of the reach was written by hand through `__private`.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// The places `Self` admit a foreign global of type `T`.
#[diagnostic::on_unimplemented(
  message = "a foreign global of type `{T}` cannot be declared for `{Self}`",
  label = "not declarable for these places",
  note = "a foreign global's type must name no decoded record, and no DOM interface where a place has no DOM"
)]
pub trait PlacesAdmit<T>: crate::rust::places_seal::PlacesSeal {}

impl<T, A, B> PlacesAdmit<T> for (A, B)
where
  A: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
  B: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
{
}

impl<T, A, B, C> PlacesAdmit<T> for (A, B, C)
where
  A: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
  B: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
  C: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
{
}

impl<T, A, B, C, D> PlacesAdmit<T> for (A, B, C, D)
where
  A: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
  B: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
  C: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
  D: crate::rust::place_environment::PlaceEnvironment + PlacesAdmit<T>,
{
}
