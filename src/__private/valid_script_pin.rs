//! `valid_script_pin`: `script_url!`'s check of a source's optional digest.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

/// Whether `integrity` is no digest or one the loader accepts: the crate-private `ScriptLoader::valid_pin`, which
/// `Block::load_script` also asserts.
pub const fn valid_script_pin(integrity: std::option::Option<&str>) -> bool {
  crate::rust::script_loader::ScriptLoader::valid_pin(integrity)
}
