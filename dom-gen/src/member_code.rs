//! `MemberCode`: the generated member code, ready to place: each owner's items, the hand owners' files and the
//! prelude.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-24T16:05:04Z @AI(PRD-875-EXT TW-7 (c) constants, on Scott's ruling "Read by name"): `constants`, appended LAST, apart from `items` so a marker with constants and no member gets no member-trait history line.
//! - 2026-11-25T03:53:57Z @AI(PRD-875-EXT TW-7 (c) optional and rest arguments and index reads, on Scott's ruling "Earlier lines on earlier text"): `earlier`, appended LAST: the items as the earlier mechanisms left them, from which a file's earlier revision lines are derived.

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
  /// Each generated marker's lib name, mapped to the inherent impl that holds its constants (`render_constants`),
  /// for a marker that holds any. A hand marker's close its file in `hand_files` instead.
  pub constants: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each generated marker's lib name, mapped to its items without the members of the optional and rest arguments
  /// and index reads mechanisms (`GeneratedMember::earlier`): the text the earlier mechanisms' revision lines, and
  /// (c)-2's, are derived from, so a file those mechanisms never changed does not claim them (Scott's ruling
  /// "Earlier lines on earlier text"). A marker none of whose members is earlier has no entry.
  pub earlier: std::collections::BTreeMap<std::string::String, std::string::String>,
}
