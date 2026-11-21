//! `RUST_KEYWORDS`: the words a member name may not be in Rust, so the naming rule gives them a trailing `_`.
//!
//! Every strict and reserved keyword of edition 2024. A trailing `_` (as `Block::if_` has) works for all of them,
//! including the ones a raw identifier cannot spell (`self`, `super`, `crate`).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// The keywords of Rust 2024.
pub const RUST_KEYWORDS: [&str; 51] = [
  "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate", "do",
  "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
  "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
  "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof", "unsafe",
  "unsized", "use", "virtual", "where", "while", "yield",
];
