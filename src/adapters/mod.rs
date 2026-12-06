//! The crate's adapters: the vendor halves of its ports (TW-10 E2).
//!
//! Each adapter implements one port and proves it to hexser with `implements(...)`. They are DATA, with no I/O:
//! an adapter here answers what a vendor's API is spelled, and the consumer's composition root chooses which one
//! a program is audited with. Adapters depend on the core and never on each other.
//!
//! Revision History
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod chromium_scripting;
pub mod web_extension_scripting;
