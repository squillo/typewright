//! `NODE_WRITERS`: the generated members that insert a node, or write text, into a parent whose content model is not
//! typed, which `dom-gen/exclusions.toml` now leaves out (the owner's rulings "Typed content model (Recommended)" and
//! "Type Range now").
//!
//! Each was generated before the typed content model, so the mechanisms before it generated it: `member_files` keeps
//! it in every view but `items` (the full text), so no earlier revision line loses what it was derived from, and its
//! owner's file carries the `node_writer_line`. Each is an `exclusions.toml` entry, which `dom-gen/tests/model.rs`
//! checks. The members the same section lists ahead (`appendChild`, `insertBefore`, `replaceChild` and the two
//! `add`s) were never generated, so they are not here.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Typed content model (Recommended)" and "Type Range now"): NEW.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
