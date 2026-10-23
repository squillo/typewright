//! The crate's hexser registration seam — PRE-DECLARED and empty at the charter; owned by W0-E.
//!
//! W0-E registers the domain value objects (`ScriptArtifact`, `ScriptSession`, `SessionOutcome`,
//! `RoundTripVector`, `JsIdent`, and later `TsModule`) through hexser 0.6.0's EXPORTED macros:
//! `hexser::hex_register_domain!(T, Role::ValueObject)` (or `#[derive(hexser::HexDomain)]` with
//! `#[hex(role = "ValueObject")]`). It does NOT copy a crate-local `register_component!`: both reasons
//! such a copy once existed are fixed in the pinned 0.6.0 (PRD-875 plan W0-E, CORRECTED 2026-10-15).
//! The graph test W0-E adds is presence-only, never a count.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: W0-E.
