//! The Python printer over the ONE language-neutral body model — PRE-DECLARED; owned by W5-HERMES.
//!
//! Scott's F3 ruling (PRD-875 plan §8.2): one script-body model in this core, one printer per
//! language, never a second body model. This module prints `domain::ts_module`'s language-neutral
//! `expr` and `stmt` nodes as typed Python for a foreign ABI that requires Python (SQUILLO_BOOK
//! ch15 §526 clause 5); the nlang_x engine's Python target prints bodies through it (UCE-JOINT
//! question 6). Python's own reserved words are this printer's to refuse, never `JsIdent`'s.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW. Three placeholder leaves declared; no items.

pub mod module;
pub mod printer;
pub mod types;
