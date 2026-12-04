//! `NODE_WRITERS`: the generated members that insert a node, or write text, into a parent whose content model is not
//! typed, which `dom-gen/exclusions.toml` now leaves out (Scott's rulings "Typed content model (Recommended)" and
//! "Type Range now").
//!
//! Each was generated before the typed content model, so the mechanisms before it generated it: `member_files` keeps
//! it in every view but `items` (the full text), so no earlier revision line loses what it was derived from, and its
//! owner's file carries the `node_writer_line`. Each is an `exclusions.toml` entry, which `dom-gen/tests/model.rs`
//! checks. The members the same section lists ahead (`appendChild`, `insertBefore`, `replaceChild` and the two
//! `add`s) were never generated, so they are not here.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(PRD-875-EXT tour gap G3, on Scott's rulings "Typed content model (Recommended)" and "Type Range now"): NEW.
//! - 2026-12-03T20:38:38Z @AI(PRD-875-EXT G3, on Scott's ruling "Typed content model (Recommended)"): Integrate content-model checks.

/// The excluded node writers that were generated, as (owner, member), the declaration's names in the file.
pub const NODE_WRITERS: &[(&str, &str)] = &[
  ("Range", "insertNode"),
  ("Range", "surroundContents"),
  ("DocumentFragment", "textContent"),
  ("Element", "insertAdjacentElement"),
  ("ParentNode", "moveBefore"),
  ("Document", "body"),
  ("HTMLTableElement", "caption"),
  ("HTMLTableElement", "tHead"),
  ("HTMLTableElement", "tFoot"),
  ("HTMLAnchorElement", "text"),
];
