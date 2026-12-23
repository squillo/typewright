//! `Distinct<B>`: `Self` and `B` are two different places (0.2.0 Phase C, census mechanism D).
//!
//! A foreign global's places (`Places`) are one place marker or a tuple of different ones, and a tuple is `Places`
//! only when each of its places is `Distinct` from every place after it. Each place marker implements it for the
//! other three and never for itself, so a tuple that names one place twice does not compile
//! (`tests/ui/typed/foreign_global_place_named_twice.rs`). Only two place markers of this crate can satisfy it: an
//! implementation elsewhere would have to name two of them, which the orphan rule refuses, and its supertrait,
//! `PlaceEnvironment`, is crate-private.
//!
//! Revision History
//! - 2026-12-22T02:16:37Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// `Self` and `B` are two different places.
#[diagnostic::on_unimplemented(
  message = "`{Self}` and `{B}` are not two different places",
  label = "a foreign global names each of its places once",
  note = "a foreign global's places are one place marker or a tuple of different ones: `(InPage, InWorker)`, never `(InPage, InPage)`"
)]
pub trait Distinct<B>: crate::rust::place_environment::PlaceEnvironment {}
