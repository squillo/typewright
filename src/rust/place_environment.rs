//! `PlaceEnvironment`: the environment a script at a place runs in, which a foreign global's places list at run time
//! (0.2.0 Phase C, census mechanism D).
//!
//! Each place marker implements it with the environment its `Script` constructor builds for, and `PlacesSeal` reads
//! it for every place a foreign global names. Its module is `pub(crate)`, as `place_seal` is, so it seals what it
//! bounds: a type this crate did not mint has no environment.
//!
//! Revision History
//! - 2026-12-22T02:16:37Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW.

/// The place's environment, as the audit and a foreign declaration name it.
pub trait PlaceEnvironment: crate::rust::place::Place {
  /// The environment a script at this place runs in.
  const ENVIRONMENT: crate::domain::environment::target_environment::Environment;
}
