//! `ChromiumScripting`: the crossing port's adapter for the Chromium extension API,
//! `chrome.scripting.executeScript`: Chrome, Brave, Edge, Opera, Vivaldi and every other Chromium browser.
//!
//! `executeScript` runs its `func` in the target tab's ISOLATED world by default, the world a content script
//! runs in, and in the page's own world when it is given `world: 'MAIN'`. So this adapter hands code from a
//! service worker to a content script and to a page, and nothing else. The path is cited from `host_member`,
//! never spelled here.
//!
//! Revision History
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW, with its test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The path `chrome.scripting.executeScript`.
const EXECUTE_SCRIPT: [&str; 3] = [
  crate::domain::ts_module::host_member::CHROME,
  crate::domain::ts_module::host_member::SCRIPTING,
  crate::domain::ts_module::host_member::EXECUTE_SCRIPT,
];

/// The crossing port's adapter for the Chromium extension API, `chrome.scripting.executeScript`: Chrome, Brave,
/// Edge, Opera, Vivaldi and every other Chromium browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, hexser::HexAdapter)]
#[hex(implements(crate::ports::crossing_port_node::CrossingPortNode))]
pub struct ChromiumScripting;

impl crate::ports::crossing_port::CrossingPort for ChromiumScripting {
  fn hands(
    &self,
    from: crate::domain::environment::target_environment::Environment,
    to: crate::domain::environment::target_environment::Environment,
  ) -> std::option::Option<&'static [&'static str]> {
    match (from, to) {
      (
        crate::domain::environment::target_environment::Environment::ServiceWorker,
        crate::domain::environment::target_environment::Environment::ContentScript
        | crate::domain::environment::target_environment::Environment::Page,
      ) => std::option::Option::Some(&EXECUTE_SCRIPT),
      _ => std::option::Option::None,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_service_worker_hands_code_to_a_content_script_or_a_page_and_nothing_else_does() {
    // Test: of all sixteen pairs of environments, exactly ServiceWorker to ContentScript and ServiceWorker to Page
    // are handed, each through `chrome.scripting.executeScript`; every other pair, a pair with itself included, is
    // `None`.
    // Justification: `executeScript` is the one host call that serializes a function and runs it elsewhere, in
    // the isolated world by default or the page's own with `world: 'MAIN'`; a crossing the port did not name
    // would let the audit read DOM code as if it ran where the DOM is.
    type Environment = crate::domain::environment::target_environment::Environment;
    let all = [
      Environment::Page,
      Environment::ContentScript,
      Environment::ServiceWorker,
      Environment::Worker,
    ];
    for from in all {
      for to in all {
        let expected: std::option::Option<&[&str]> = match (
          from == Environment::ServiceWorker,
          to == Environment::ContentScript || to == Environment::Page,
        ) {
          (true, true) => std::option::Option::Some(&["chrome", "scripting", "executeScript"]),
          _ => std::option::Option::None,
        };
        std::assert_eq!(
          crate::ports::crossing_port::CrossingPort::hands(&super::ChromiumScripting, from, to),
          expected,
          "{from} to {to}"
        );
      }
    }
  }
}
