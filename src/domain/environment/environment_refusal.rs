//! `EnvironmentRefusal`: why a program cannot run in the environment it was audited for.
//!
//! The audit (`audit::audit`) answers with the FIRST of these in source order. Each names what was refused,
//! the environment, and the capability that environment lacks, in plain words.
//!
//! Revision History
//! - 2026-11-20T04:37:25Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW.
//! - 2026-11-25T23:18:07Z @AI(typewright-v1 TW-7 step (e), on the owner's ruling "Admit in_worker names"): `HostType`'s doc says a name lib.webworker.d.ts declares too is not refused (doc only; no message or expected value changes).
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-29T00:44:33Z @AI(typewright-v1 TW-10 E2, on the owner's ruling "Refuse in every env (Recommended)"): `NodeGlobal` and `NodeModule`, appended last, and their message test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A refusal from the environment audit.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum EnvironmentRefusal {
  /// The program reads a host global the environment does not have.
  #[error(
    "the global {name:?} is refused in a {environment}: it belongs to the {capability} capability, which a {environment} does not have"
  )]
  Global {
    /// Where the program was audited to run.
    environment: crate::domain::environment::target_environment::Environment,
    /// The capability the global belongs to.
    capability: crate::domain::environment::capability::Capability,
    /// The global as the program spells it.
    name: std::string::String,
  },
  /// The program reaches, from a host global, a member the environment does not have.
  #[error(
    "the member {name:?} is refused in a {environment}: it belongs to the {capability} capability, which a {environment} does not have"
  )]
  Member {
    /// Where the program was audited to run.
    environment: crate::domain::environment::target_environment::Environment,
    /// The capability the member belongs to.
    capability: crate::domain::environment::capability::Capability,
    /// The member as the program spells it.
    name: std::string::String,
  },
  /// The program names a DOM interface (a check, a type, a node list) where there is no DOM, one lib.webworker.d.ts
  /// does not declare too (the owner's ruling "Admit in_worker names").
  #[error(
    "the DOM interface {interface:?} is refused in a {environment}: a {environment} has no DOM"
  )]
  HostType {
    /// Where the program was audited to run.
    environment: crate::domain::environment::target_environment::Environment,
    /// The interface as the program spells it.
    interface: std::string::String,
  },
  /// The program writes HTML into a document where there is no DOM.
  #[error(
    "an HTML sink write is refused in a {environment}: a {environment} has no DOM to write into"
  )]
  HtmlSink {
    /// Where the program was audited to run.
    environment: crate::domain::environment::target_environment::Environment,
  },
  /// The program hands code from one environment to another, and no host call does that.
  #[error(
    "a crossing from a {from} to a {to} is refused: the crossing port names no host call that hands code from a {from} to a {to}"
  )]
  Crossing {
    /// Where the crossing is written.
    from: crate::domain::environment::target_environment::Environment,
    /// Where the crossed code runs.
    to: crate::domain::environment::target_environment::Environment,
  },
  /// A foreign read lacks a visible declaration for its execution environment.
  #[error("the foreign global {name:?} is unavailable in a {environment}")]
  ForeignGlobal {
    /// The environment where the read runs.
    environment: crate::domain::environment::target_environment::Environment,
    /// The name at the read.
    name: std::string::String,
  },
  /// The program reads a free name only Node.js defines (`node_surface::NodeSurface`) and does not declare it.
  /// Appended last (TW-10 E2, the owner's ruling "Refuse in every env (Recommended)").
  #[error(
    "the Node.js global {name:?} is refused in a {environment}: typewright prints browser scripts, and a {environment} has no Node.js globals"
  )]
  NodeGlobal {
    /// Where the program was audited to run.
    environment: crate::domain::environment::target_environment::Environment,
    /// The name as the program spells it.
    name: std::string::String,
  },
  /// The program imports a Node.js built-in module (`node_surface::NodeSurface`). Appended last (TW-10 E2).
  #[error(
    "the Node.js module {specifier:?} is refused in a {environment}: typewright prints browser scripts, and a {environment} cannot load a Node.js built-in"
  )]
  NodeModule {
    /// Where the program was audited to run.
    environment: crate::domain::environment::target_environment::Environment,
    /// The specifier as the program writes it.
    specifier: std::string::String,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_refusal_names_what_was_refused_and_why() {
    // Test: each variant's message names the environment and the refused thing, and the capability or the
    // missing DOM or host call that is the reason.
    // Justification: a refusal is read by a person deciding what to change; a message without the reason
    // would send them to the audit's source.
    type Environment = crate::domain::environment::target_environment::Environment;
    type Capability = crate::domain::environment::capability::Capability;
    std::assert_eq!(
      super::EnvironmentRefusal::Global {
        environment: Environment::ServiceWorker,
        capability: Capability::Dom,
        name: std::string::String::from("document"),
      }
      .to_string(),
      "the global \"document\" is refused in a service-worker: it belongs to the dom capability, which a service-worker does not have"
    );
    std::assert_eq!(
      super::EnvironmentRefusal::Member {
        environment: Environment::ContentScript,
        capability: Capability::ExtensionScripting,
        name: std::string::String::from("scripting"),
      }
      .to_string(),
      "the member \"scripting\" is refused in a content-script: it belongs to the extension-scripting capability, which a content-script does not have"
    );
    std::assert_eq!(
      super::EnvironmentRefusal::HostType {
        environment: Environment::Worker,
        interface: std::string::String::from("HTMLElement"),
      }
      .to_string(),
      "the DOM interface \"HTMLElement\" is refused in a worker: a worker has no DOM"
    );
    std::assert_eq!(
      super::EnvironmentRefusal::HtmlSink {
        environment: Environment::ServiceWorker,
      }
      .to_string(),
      "an HTML sink write is refused in a service-worker: a service-worker has no DOM to write into"
    );
    std::assert_eq!(
      super::EnvironmentRefusal::Crossing {
        from: Environment::Page,
        to: Environment::Page,
      }
      .to_string(),
      "a crossing from a page to a page is refused: the crossing port names no host call that hands code from a page to a page"
    );
  }

  #[test]
  fn the_node_refusals_name_the_name_or_the_module_and_why() {
    // Test: each Node.js refusal's message, word for word.
    // Justification: the message is what an author reads; it names the spelling, the environment and the reason.
    type Environment = crate::domain::environment::target_environment::Environment;
    std::assert_eq!(
      super::EnvironmentRefusal::NodeGlobal {
        environment: Environment::Page,
        name: std::string::String::from("require"),
      }
      .to_string(),
      "the Node.js global \"require\" is refused in a page: typewright prints browser scripts, and a page has no Node.js globals"
    );
    std::assert_eq!(
      super::EnvironmentRefusal::NodeModule {
        environment: Environment::Worker,
        specifier: std::string::String::from("node:fs"),
      }
      .to_string(),
      "the Node.js module \"node:fs\" is refused in a worker: typewright prints browser scripts, and a worker cannot load a Node.js built-in"
    );
  }
}
