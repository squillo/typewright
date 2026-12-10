//! `Unnarrowed`: a type TypeScript spells `unknown`, so nothing about its value is known until a guard narrows it:
//! `Unknown` and `JsonValue`. The `typeof` guards (`Block::guard_boolean`) take one; a value of any other type
//! already has its type, so a guard of it is refused at compile time (pinned by `tests/ui`).
//!
//! Revision History
//! - 2026-12-10T13:17:49Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G15).

/// A type spelled `unknown`, whose value a `typeof` guard narrows.
pub trait Unnarrowed: crate::rust::ty::Ty {}

impl Unnarrowed for crate::rust::unknown::Unknown {}

impl Unnarrowed for crate::rust::json_value::JsonValue {}
