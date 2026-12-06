//! The environments a generated script is built FOR, as domain data (typewright-v1 TW-10, wave E1).
//!
//! A script runs in a page, in an extension's content script, in an extension's service worker or in a
//! plain worker, and each of those has a different set of globals. This module names the four
//! (`target_environment::Environment`), names what a script may reach as a closed set
//! (`capability::Capability`), says which environment has which (`environment_profile::EnvironmentProfile`),
//! and says which host member names each capability covers (`capability_members`), citing the one const
//! per spelling in `domain::ts_module::host_member` and never respelling a name.
//!
//! It is all value data: no I/O, no state, no port. Nothing here CHOOSES an environment; the consumer's
//! composition root does (the design book ch15 §427), which is why `Environment` has no `Default`. There is
//! no filesystem or Node capability, and a test pins that none of the member names is a Node name.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-10 E1): NEW.
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `environment_refusal` and `audit`, appended last.
//! - 2026-11-28T21:17:32Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-29T00:44:33Z @AI(typewright-v1 TW-10 E2, on the owner's ruling "Refuse in every env (Recommended)"): `node_surface`, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod capability;
pub mod capability_members;
pub mod environment_profile;
pub mod target_environment;

// typewright-v1 TW-10 E2, the capability audit (2026-11-20), appended last.
pub mod audit;
pub mod environment_refusal;

// Per-module host declarations and the crossing port.
mod audit_context;

// The Node.js-only names and module specifiers the audit refuses, appended last (TW-10 E2).
mod node_surface;
