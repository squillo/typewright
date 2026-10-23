//! What the generator hands a consumer: the script's kind and its two projections, no digest.
//!
//! A `ScriptArtifact` is the body realizer/1 `EmitTimeBytes` carries under
//! `S-PRD687-REALIZER-PROTOCOL-1`; the digest of those bytes is realizer/1's to compute and verify,
//! never this crate's (PRD-875 plan D7; SQUILLO_BOOK ch15 §527 "Where this generator stops").
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(PRD-875 W0-A): NEW. `script_kind`, `script_artifact`.

pub mod script_artifact;
pub mod script_kind;
