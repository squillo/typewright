//! `valid_script_url`: `script_url!`'s check of a source's URL.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

/// Whether `url` is a source the loader accepts: the crate-private `ScriptLoader::valid`, which `Block::load_script`
/// also asserts.
pub const fn valid_script_url(url: &str) -> bool {
  crate::rust::script_loader::ScriptLoader::valid(url)
}
