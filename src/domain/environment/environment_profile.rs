//! `EnvironmentProfile`: the capabilities an environment has. A value, computed by a pure function.
//!
//! | Environment | Has | Does not have |
//! |---|---|---|
//! | `Page` | the DOM, events, network, timers, the global scope, the language | any extension API |
//! | `ContentScript` | everything a page has, and the extension runtime | `chrome.scripting` |
//! | `ServiceWorker` | events, network, timers, the global scope, the language, the extension runtime and `chrome.scripting` | the DOM |
//! | `Worker` | events, network, timers, the global scope, the language | the DOM and any extension API |
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-10 E1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The capabilities every environment has, in `Capability`'s declaration order.
const SHARED: [crate::domain::environment::capability::Capability; 5] = [
  crate::domain::environment::capability::Capability::Events,
  crate::domain::environment::capability::Capability::Network,
  crate::domain::environment::capability::Capability::Timers,
  crate::domain::environment::capability::Capability::GlobalScope,
  crate::domain::environment::capability::Capability::Language,
];

/// An environment and what a script running in it may reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnvironmentProfile {
  /// The environment.
  environment: crate::domain::environment::target_environment::Environment,
}

impl EnvironmentProfile {
  /// The profile of `environment`.
  ///
  /// ```
  /// let worker = typewright::domain::environment::environment_profile::EnvironmentProfile::of(
  ///   typewright::domain::environment::target_environment::Environment::ServiceWorker,
  /// );
  /// std::assert!(!worker.has(typewright::domain::environment::capability::Capability::Dom));
  /// std::assert!(worker.has(typewright::domain::environment::capability::Capability::ExtensionScripting));
  /// ```
  pub const fn of(
    environment: crate::domain::environment::target_environment::Environment,
  ) -> EnvironmentProfile {
    EnvironmentProfile { environment }
  }

  /// The environment this is the profile of.
  pub const fn environment(&self) -> crate::domain::environment::target_environment::Environment {
    self.environment
  }

  /// Whether a script in this environment may reach `capability`.
  pub fn has(&self, capability: crate::domain::environment::capability::Capability) -> bool {
    SHARED.contains(&capability)
      || std::matches!(
        (self.environment, capability),
        (
          crate::domain::environment::target_environment::Environment::Page
            | crate::domain::environment::target_environment::Environment::ContentScript,
          crate::domain::environment::capability::Capability::Dom,
        ) | (
          crate::domain::environment::target_environment::Environment::ContentScript
            | crate::domain::environment::target_environment::Environment::ServiceWorker,
          crate::domain::environment::capability::Capability::ExtensionRuntime,
        ) | (
          crate::domain::environment::target_environment::Environment::ServiceWorker,
          crate::domain::environment::capability::Capability::ExtensionScripting,
        )
      )
  }

  /// Every capability this environment has, in `Capability`'s declaration order.
  pub fn capabilities(&self) -> std::vec::Vec<crate::domain::environment::capability::Capability> {
    crate::domain::environment::capability::Capability::ALL
      .into_iter()
      .filter(|capability| self.has(*capability))
      .collect()
  }

  /// Whether the host member spelled `name` is one a script in this environment may reach. `false` for a
  /// spelling no host member has.
  pub fn allows_member(&self, name: &str) -> bool {
    crate::domain::environment::capability_members::capability_of(name)
      .is_some_and(|capability| self.has(capability))
  }
}

#[cfg(test)]
mod tests {
  type Capability = crate::domain::environment::capability::Capability;
  type Environment = crate::domain::environment::target_environment::Environment;

  fn names(environment: Environment) -> std::vec::Vec<&'static str> {
    super::EnvironmentProfile::of(environment)
      .capabilities()
      .into_iter()
      .map(Capability::name)
      .collect()
  }

  #[test]
  fn each_environment_has_exactly_its_capabilities() {
    // Test: the four profiles, pinned by capability name.
    // Justification: this table IS the bifurcation: a service worker with the DOM, or a page with the
    // extension API, is the defect the whole wave exists to make unrepresentable.
    std::assert_eq!(
      names(Environment::Page),
      [
        "dom",
        "events",
        "network",
        "timers",
        "global-scope",
        "language"
      ]
    );
    std::assert_eq!(
      names(Environment::ContentScript),
      [
        "dom",
        "events",
        "network",
        "timers",
        "global-scope",
        "language",
        "extension-runtime"
      ]
    );
    std::assert_eq!(
      names(Environment::ServiceWorker),
      [
        "events",
        "network",
        "timers",
        "global-scope",
        "language",
        "extension-runtime",
        "extension-scripting"
      ]
    );
    std::assert_eq!(
      names(Environment::Worker),
      ["events", "network", "timers", "global-scope", "language"]
    );
  }

  #[test]
  fn document_never_reaches_a_worker_and_scripting_never_reaches_a_page() {
    // Test: `document` is allowed in a page and a content script and refused in both workers;
    // `executeScript` is allowed only in the service worker; `fetch` everywhere; an unknown spelling nowhere.
    // Justification: the member-level reading of the table above, through the consts, as the audit will ask.
    let allows = |environment: Environment, name: &str| {
      super::EnvironmentProfile::of(environment).allows_member(name)
    };
    let document = crate::domain::ts_module::host_member::DOCUMENT;
    let scripting = crate::domain::ts_module::host_member::EXECUTE_SCRIPT;
    let fetch = crate::domain::ts_module::host_member::FETCH;
    std::assert_eq!(
      Environment::ALL.map(|environment| allows(environment, document)),
      [true, true, false, false]
    );
    std::assert_eq!(
      Environment::ALL.map(|environment| allows(environment, scripting)),
      [false, false, true, false]
    );
    std::assert_eq!(
      Environment::ALL.map(|environment| allows(environment, fetch)),
      [true, true, true, true]
    );
    for environment in Environment::ALL {
      std::assert!(!allows(environment, "require"), "{environment}");
      std::assert_eq!(
        super::EnvironmentProfile::of(environment).environment(),
        environment
      );
    }
  }
}
