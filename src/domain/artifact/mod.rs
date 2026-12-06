//! What the generator hands a consumer: the script's kind and its two projections, no digest.
//!
//! A `ScriptArtifact` is the body realizer/1 `EmitTimeBytes` carries under
//! `S-PRD687-REALIZER-PROTOCOL-1`; the digest of those bytes is realizer/1's to compute and verify,
//! never this crate's (typewright-v1 plan D7; the design book ch15 §527 "Where this generator stops").
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `script_kind`, `script_artifact`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod script_artifact;
pub mod script_kind;
