//! The crate's ports — EMPTY at the charter, on purpose (PRD-875 plan D3).
//!
//! A port exists only where a production consumer receives it injected and a second adapter can stand
//! behind it (SQUILLO_BOOK ch15 §128, §187). The ONE planned port is `ScriptExecutorPort` (execute a
//! `ScriptSession`), token `S-SCRIPT-EXECUTOR-1`, minted OPEN by QA-BROWSER in the change that adds
//! its second and third adapters (Chrome over CDP and WebKit), with its own `//!` basis and the
//! ch15 §355:92 re-read. No seal is ever opened by a cargo feature. QA-BROWSER adds its module line here.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(PRD-875 W0-A): NEW, empty. The only planned port's owner: QA-BROWSER.
