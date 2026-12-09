//! The crate's errors: one CLOSED enum per area, no `Other`, no feature-gated variant (plan D12).
//!
//! A refusal this crate cannot name is a refusal it has not thought about yet, so there is no
//! catch-all. Identifier refusals, regular-expression refusals, printer refusals and vector-data
//! refusals are four areas with four enums; a new refusal is a LAST-POSITION variant (the design book
//! ch15 §172).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Three areas declared and filled.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the vector-data area (`vector_error`).
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): a fifth area, `build_error`: why the typed layer
//!   refused to build a script.
//! - 2026-10-22T19:50:00Z @AI(typewright-v1 TW-3): the `build_error` declaration is WITHHELD until the
//!   typed layer's first green compile (see `domain/mod.rs`); the file is inert while undeclared.
//! - 2026-10-23T00:05:00Z @AI(typewright-v1 TW-3): `build_error` RE-DECLARED with `domain::typed`
//!   (the entry above is superseded); RED returns this file to its withheld form.
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's ruling "One Rust-semantic core"): a sixth
//!   area, `data_model_error`: why a declaration of the data model has no TypeScript spelling.
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): a seventh
//!   area, `serde_trace_error`: why a Rust type traced through its serde impl has no declaration. Not behind the
//!   `serde-trace` feature, so no area differs by feature.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:27:37Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `ts_rs_error`, appended last: why a ts-rs declaration was not imported. Not behind the `ts-rs` feature.

pub mod build_error;
pub mod ident_error;
pub mod print_error;
pub mod regex_error;
pub mod vector_error;
// typewright-v1, the data model (2026-11-19), appended last.
pub mod data_model_error;
// typewright-v1, the Rust front end (2026-11-19), appended last.
pub mod serde_trace_error;
// typewright-v1, the ts-rs integration (2026-12-08), appended last.
pub mod ts_rs_error;
