//! `MemberCode`: the generated member code, ready to place: each owner's items, the hand owners' files and the
//! prelude.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): `constants`, appended LAST, apart from `items` so a marker with constants and no member gets no member-trait history line.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments and index reads, on the owner's ruling "Earlier lines on earlier text"): `earlier`, appended LAST: the items as the earlier mechanisms left them, from which a file's earlier revision lines are derived.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads and gated globals): `class_and_global_items`, appended LAST: the class reads and the globals of each file, apart from its member code.
//! - 2026-11-25T17:47:18Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Out of every earlier line"): `before_promise`, appended LAST: the items without the members that name a promise, from which the optional-and-rest, index and constants lines are derived; `earlier` leaves those members out too (doc).
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): `targets`, appended LAST: each generated marker's `ListenTarget` impl, apart from its member code.
//! - 2026-11-26T14:28:06Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): `before_arrays` and `class_and_global_before_arrays`, appended LAST: the items, and the class reads and globals, as the mechanisms before arrays left them, from which the later mechanisms' lines are derived; `earlier` and `before_promise` leave out what arrays generated too (doc).
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): `sunk`, appended LAST: the owners that lost a member to the HTML-sink name rule.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through member code.
//! - 2026-11-29T21:37:53Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): `constructors`, appended LAST: each generated class's checked constructor arguments, apart from every earlier view.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Typed content model (Recommended)" and "Type Range now"): `unwritten`, appended LAST: each owner that lost a member to `NODE_WRITERS`.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// Each generated marker's lib name, mapped to its items without the members of the optional and rest arguments,
  /// index reads and Promise spelling mechanisms (`GeneratedMember::earlier`): the text the earlier mechanisms'
  /// revision lines, and (c)-2's, are derived from, so a file those mechanisms never changed does not claim them
  /// (the owner's rulings "Earlier lines on earlier text" and "Out of every earlier line"). It leaves out what arrays
  /// generated too, as `before_arrays` does. A marker none of whose members is earlier has no entry.
  pub earlier: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each lib name, mapped to the items its file gains beside its member code: the class reads of its statics
  /// (`ClassOf`) and the globals it declares (`Block` methods). They are kept apart from `items`, `earlier` and
  /// `before_promise`, so neither (c)-2's line nor an earlier mechanism's is derived from them.
  pub class_and_global_items: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each generated marker's lib name, mapped to its items without the members that name a `Promise`
  /// (`GeneratedMember::before_promise`): the items as the optional and rest arguments and index reads mechanisms
  /// left them, from which their lines and the constants line are derived, so a file whose only such member names a
  /// promise does not claim them (the owner's ruling "Out of every earlier line"). It leaves out what arrays generated
  /// too, as `before_arrays` does. A marker with no such member has no entry.
  pub before_promise: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each generated marker's lib name, mapped to its `ListenTarget` impl, kept apart from `items` so a marker with
  /// no members is not documented as having a member trait; a hand marker's impl is in its members file.
  pub targets: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each lib name, mapped to its items as the mechanisms before arrays left them: no member that names an array
  /// marker or a dictionary only arrays made buildable (`GeneratedMember::before_arrays`), nothing of such a
  /// dictionary's own, and a builder without the setters arrays made mappable; a hand marker's `ListenTarget` impl is
  /// here as it is in `items`. The Promise, class reads, globals, listen and tag lines are derived from it, so a file
  /// only arrays changed does not claim them (the arrays extension of the owner's rulings "Earlier lines on earlier
  /// text" and "Out of every earlier line"). A marker with no such item has no entry.
  pub before_arrays: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each lib name, mapped to its class reads and globals as the mechanisms before arrays left them (each
  /// `before_arrays`), for the same lines.
  pub class_and_global_before_arrays:
    std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each lib name whose owner lost a member to the HTML-sink name rule: one named in `html_sink_members`, which
  /// `MemberName::new` refuses, so it is in no view (the owner's ruling "Exclude in dom-gen"). Its file carries the
  /// `sink_member_line`.
  pub sunk: std::collections::BTreeSet<std::string::String>,
  /// Complete members visible before collection mapping.
  pub before_collections: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Class and global declarations visible before collection mapping.
  pub class_and_global_before_collections:
    std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each generated class's lib name, mapped to its checked constructor arguments (`render_constructors`). They are
  /// in no earlier view: only the full text of the class's file holds them, so only its `constructor_line` is derived
  /// from them.
  pub constructors: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// Each lib name whose owner lost a member to `NODE_WRITERS`: a node writer where the parent's content model is not
  /// typed, left out of the full text and kept in every earlier view (the owner's rulings "Typed content model
  /// (Recommended)" and "Type Range now"). Its file carries the `node_writer_line`.
  pub unwritten: std::collections::BTreeSet<std::string::String>,
}
