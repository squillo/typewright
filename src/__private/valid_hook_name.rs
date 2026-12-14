//! `valid_hook_name`: `hook_contract!`'s and `hook_entry!`'s check of a name.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

/// Whether `name` may be a hook contract's global or a hook entry's name: the crate-private
/// `rust::valid_hook_name::valid_hook_name`, which `Block::export_hooks` and `HookWrites::set` also assert.
pub const fn valid_hook_name(name: &str) -> bool {
  crate::rust::valid_hook_name::valid_hook_name(name)
}
