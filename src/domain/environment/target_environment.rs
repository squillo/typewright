//! `Environment`: where a generated script runs. Four, named by platform, never by a consumer.
//!
//! The file is `target_environment` and not `environment` so the module does not repeat its parent's name.
//!
//! There is NO `Default`: a library that picked an environment would be choosing for its caller
//! (the design book ch15 §427). The consumer's composition root names one.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-10 E1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Where a script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Environment {
  /// A document's own script: the DOM, and no extension API.
  Page,
  /// An extension's content script: the page's DOM in an isolated world, plus the extension runtime.
  ContentScript,
  /// An extension's service worker: the extension API, and no DOM.
  ServiceWorker,
  /// A plain worker global scope: no DOM and no extension API.
  Worker,
}

impl Environment {
  /// Every environment, in declaration order.
  pub const ALL: [Environment; 4] = [
    Environment::Page,
    Environment::ContentScript,
    Environment::ServiceWorker,
    Environment::Worker,
  ];

  /// The environment's name, as a refusal spells it.
  pub const fn name(self) -> &'static str {
    match self {
      Environment::Page => "page",
      Environment::ContentScript => "content-script",
      Environment::ServiceWorker => "service-worker",
      Environment::Worker => "worker",
    }
  }
}

impl std::fmt::Display for Environment {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(Environment::name(*self))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn there_are_four_environments_each_named_once() {
    // Test: `ALL` holds the four in declaration order and their names differ.
    // Justification: the owner's ruling D1 minted exactly these four; a fifth is a LAST-POSITION addition.
    std::assert_eq!(
      super::Environment::ALL.map(super::Environment::name),
      ["page", "content-script", "service-worker", "worker"]
    );
    std::assert_eq!(
      super::Environment::ServiceWorker.to_string(),
      "service-worker"
    );
  }
}
