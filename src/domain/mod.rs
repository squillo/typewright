//! The generator's domain: pure values and pure functions, no I/O, no state, no lock.
//!
//! `js_literal`, `artifact` and `vectors` are filled at the charter (typewright-v1 W0-A). `ts_module`
//! (M1A, M1B) and `compile_native` (M1B) are PARTLY filled: the model, the one printer and the
//! compile cover the subset the first generated seam needs (`ts_module`'s `//!` lists which leaves
//! are filled and which are still placeholders). `py_module` (W5-HERMES) and `syntax` (W0-C, behind
//! the `syntax` feature) are pre-declared so each later section edits only its own leaf files.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW. Every planned domain module declared.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   docs only: `ts_module` and `compile_native` are partly filled; no declaration changes.
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): `typed` declared, appended after `ts_module`: the
//!   typed construction facade over the one body model. No other declaration changes.
//! - 2026-10-22T19:50:00Z @AI(typewright-v1 TW-3): the `typed` declaration is WITHHELD (commented out
//!   below) until the typed layer's first green compile in a claimed build turn. The files exist on
//!   disk and are inert while undeclared; they had never been compiled, and this crate is built by
//!   every workspace build and by the a consumer site realizer root, so declaring unverified code here
//!   would turn every other lane's build red on a compile error of mine. The line comes back, and
//!   this entry is superseded, in the same edit that records the green compile.
//! - 2026-10-23T00:05:00Z @AI(typewright-v1 TW-3): `typed` RE-DECLARED for the typed layer's first
//!   compile, in a claimed step (the entry above is superseded). The gate is ONE line, `cargo check -p
//!   typewright --lib --tests --locked`; RED returns this file to its withheld form by a guarded
//!   reverse of this unit only.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-17T16:30:00Z @AI(typewright-v1): `environment` (TW-10 E1) and `svelte` (TW-11 L12) declared, appended last.
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, on the owner's ruling "One Rust-semantic core"): `data_model` declared, appended last: the one declaration model Rust and N Lang lower into, and its one TypeScript mapping.
//! - 2026-11-19T14:55:52Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `typed` is no longer declared here; the typed layer is the crate-root module `rust` (`src/rust/`).
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `compile_for_environment`, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod artifact;
pub mod compile_native;
pub mod js_literal;
pub mod py_module;
#[cfg(feature = "syntax")]
pub mod syntax;
pub mod ts_module;
pub mod vectors;
// typewright-v1 TW-10 E1 and TW-11 L12 (2026-11-17), appended last.
pub mod environment;
pub mod svelte;
// typewright-v1, the data model (2026-11-19, the owner's ruling "One Rust-semantic core"), appended last.
pub mod data_model;
// typewright-v1 TW-10 E2, the audited door (2026-11-20), appended last.
pub mod compile_for_environment;
