//! `valid_export_name`: `module_export!`'s check of an export's name.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

/// Whether `name` may be an export's name: the crate-private `rust::valid_member_name::valid_member_name`, the rule
/// `MemberName::new` applies when `narrow` types the namespace and `export` reads the member.
pub const fn valid_export_name(name: &str) -> bool {
  crate::rust::valid_member_name::valid_member_name(name)
}
