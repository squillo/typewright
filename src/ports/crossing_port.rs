//! `CrossingPort`: which host call hands code from one environment to another (TW-10 E2).
//!
//! An extension's service worker hands a function to the page through a vendor API: Chromium browsers spell it
//! `chrome.scripting.executeScript`, Firefox and Safari `browser.scripting.executeScript`. Which spelling a
//! program uses is the vendor's business, so the core asks this port and never spells it (the owner's ruling "Port +
//! two adapters", 2026-11-20). The capability audit (`domain::environment::audit`) allows a crossing marker
//! only where the port names a host call for it. The adapters are in `adapters`; the consumer's composition root
//! chooses one, and the core ships no default.
//!
//! Revision History
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The host calls that hand code from one environment to another.
pub trait CrossingPort {
  /// The host call that hands a function from `from` to `to`, as the path of names it is read through, or
  /// `None` when no host call does.
  fn hands(
    &self,
    from: crate::domain::environment::target_environment::Environment,
    to: crate::domain::environment::target_environment::Environment,
  ) -> std::option::Option<&'static [&'static str]>;
}
