//! The crate's errors: one CLOSED enum per area, no `Other`, no feature-gated variant (plan D12).
//!
//! A refusal this crate cannot name is a refusal it has not thought about yet, so there is no
//! catch-all. Identifier refusals, regular-expression refusals, printer refusals and vector-data
//! refusals are four areas with four enums; a new refusal is a LAST-POSITION variant (SQUILLO_BOOK
//! ch15 §172).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(PRD-875 W0-A): NEW. Three areas declared and filled.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): the vector-data area (`vector_error`).
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): a fifth area, `build_error`: why the typed layer
//!   refused to build a script.
//! - 2026-10-22T19:50:00Z @AI(PRD-875-EXT TW-3): the `build_error` declaration is WITHHELD until the
//!   typed layer's first green compile (see `domain/mod.rs`); the file is inert while undeclared.
//! - 2026-10-23T00:05:00Z @AI(PRD-875-EXT TW-3): `build_error` RE-DECLARED with `domain::typed`
//!   (the entry above is superseded); RED returns this file to its withheld form.

pub mod build_error;
pub mod ident_error;
pub mod print_error;
pub mod regex_error;
pub mod vector_error;
