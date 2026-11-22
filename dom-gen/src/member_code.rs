//! `MemberCode`: the generated member code, ready to place: each owner's items, the hand owners' files and the
//! prelude.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.

/// What `member_files` renders.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemberCode {
  /// Each generated marker's lib name, mapped to the items its file gains: its member trait and blanket impl, and
  /// the inherent methods that settle a name two of its owners share.
  pub items: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// The file of each hand marker's members, under the core area: its module name and its text.
  pub hand_files: std::vec::Vec<(std::string::String, std::string::String)>,
  /// `src/rust/dom/prelude.rs`.
  pub prelude: std::string::String,
}
