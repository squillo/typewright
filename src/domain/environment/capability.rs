//! `Capability`: one thing a script may reach in the environment it runs in. A closed set.
//!
//! Each variant is a group of host members that exist or do not exist TOGETHER in an environment. The set
//! is closed and matched exhaustively; a new capability is appended LAST. There is deliberately no
//! filesystem or Node capability: nothing this crate generates runs where one exists.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-10 E1): NEW.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "One reductive landing first"): comment only. `Dom` names the window and `GlobalScope` names `self`, the two names the capability table now files under them.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): comment only. `ExtensionRuntime` names `chrome.runtime`, a port's events and `chrome.storage`; `ExtensionScripting` names the registered content scripts and `chrome.permissions`, which a content script lacks too.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What a script may reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Capability {
  /// The window, the document and its elements, their geometry, styles, observers and animation frames.
  Dom,
  /// Registering an event listener on an event target (`addEventListener`).
  Events,
  /// The network (`fetch`).
  Network,
  /// Timers (`setTimeout`, `clearTimeout`).
  Timers,
  /// The global scope's own members that every environment has: `globalThis` and `self`, `location` and
  /// its `origin`, and `postMessage`.
  GlobalScope,
  /// The language's built-in objects and methods (`JSON`, `Map`, `Promise`, `Reflect`, array methods).
  Language,
  /// The extension API every extension context has: the `chrome` global, the message sender's fields,
  /// `chrome.runtime`, a port's events and `chrome.storage`.
  ExtensionRuntime,
  /// `chrome.scripting` (injecting a function into a page, registering content scripts) and `chrome.permissions`:
  /// the extension API a content script does not have. Of the four environments, only an extension's service worker
  /// has it.
  ExtensionScripting,
}

impl Capability {
  /// Every capability, in declaration order.
  pub const ALL: [Capability; 8] = [
    Capability::Dom,
    Capability::Events,
    Capability::Network,
    Capability::Timers,
    Capability::GlobalScope,
    Capability::Language,
    Capability::ExtensionRuntime,
    Capability::ExtensionScripting,
  ];

  /// The capability's name, as a refusal spells it.
  pub const fn name(self) -> &'static str {
    match self {
      Capability::Dom => "dom",
      Capability::Events => "events",
      Capability::Network => "network",
      Capability::Timers => "timers",
      Capability::GlobalScope => "global-scope",
      Capability::Language => "language",
      Capability::ExtensionRuntime => "extension-runtime",
      Capability::ExtensionScripting => "extension-scripting",
    }
  }
}

impl std::fmt::Display for Capability {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(Capability::name(*self))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_set_is_closed_ordered_and_named_once_each() {
    // Test: `ALL` is strictly ascending in declaration order, and no two capabilities share a name.
    // Justification: `ALL` is the population every table test walks, so a missing or repeated entry would
    // hide a capability from them; the names appear in refusals and must tell the capabilities apart.
    for pair in super::Capability::ALL.windows(2) {
      std::assert!(pair[0] < pair[1], "{:?} then {:?}", pair[0], pair[1]);
    }
    for (index, left) in super::Capability::ALL.iter().enumerate() {
      for right in &super::Capability::ALL[index + 1..] {
        std::assert_ne!(left.name(), right.name());
      }
      std::assert_eq!(left.to_string(), left.name());
    }
  }

  #[test]
  fn no_capability_reaches_a_filesystem_or_node() {
    // Test: no capability's name mentions a filesystem, Node or a process.
    // Justification: the negative half of the design. A filesystem capability arrives only as a new
    // LAST-POSITION variant under its own ruling, and this pin is what that change has to move.
    for capability in super::Capability::ALL {
      for forbidden in ["fs", "file", "node", "process"] {
        std::assert!(!capability.name().contains(forbidden), "{capability}");
      }
    }
  }
}
