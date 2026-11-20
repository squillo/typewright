//! The crate's adapters: the vendor halves of its ports (TW-10 E2).
//!
//! Each adapter implements one port and proves it to hexser with `implements(...)`. They are DATA, with no I/O:
//! an adapter here answers what a vendor's API is spelled, and the consumer's composition root chooses which one
//! a program is audited with. Adapters depend on the core and never on each other.
//!
//! Revision History
//! - 2026-11-20T05:03:01Z @AI(PRD-875-EXT TW-10 E2, the capability audit, on Scott's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW.

pub mod chromium_scripting;
pub mod web_extension_scripting;
