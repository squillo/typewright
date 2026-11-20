//! The crate's ports (SQUILLO_BOOK ch15 §128, §187: a port exists only where a production consumer receives it
//! injected and a second adapter stands behind it).
//!
//! - `crossing_port` (TW-10 E2, Scott's ruling "Port + two adapters", 2026-11-20): which host call hands code from
//!   one environment to another, asked by the capability audit. Its adapters, `ChromiumScripting` and
//!   `WebExtensionScripting`, are in `adapters`; ext_core's composition root injects one. `crossing_port_node` is
//!   its hexser node.
//! - `ScriptExecutorPort` (execute a `ScriptSession`), token `S-SCRIPT-EXECUTOR-1`, is still reserved: QA-BROWSER
//!   mints it OPEN in the change that adds its second and third adapters (Chrome over CDP and WebKit), with its own
//!   `//!` basis and the ch15 §355:92 re-read, and adds its module line here. No seal is ever opened by a cargo
//!   feature.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(PRD-875 W0-A): NEW, empty. The only planned port's owner: QA-BROWSER.
//! - 2026-11-20T05:03:01Z @AI(PRD-875-EXT TW-10 E2, the capability audit, on Scott's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): the crossing port and its node, appended last; the doc no longer says the module is empty.

// PRD-875-EXT TW-10 E2, the crossing port (2026-11-20), appended last.
pub mod crossing_port;
pub mod crossing_port_node;
