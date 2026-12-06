//! `NavigationApi`: the ways a script asks the page to navigate, one closed set with one home.
//!
//! A host RECORDS a navigation (`HostEffect::Navigation`) and never performs it: what a loaded page does
//! next is not something a test host can certify, and the document the run was started on stays where it
//! is. The census of the shipped seams (typewright-v1 P1) found `location.replace` (6), `location.assign`
//! (2) and an assignment to `location.href`; those three are here. `location.reload`, `history.pushState`
//! and an assignment to `location.hash`, `search` or `pathname` are not bound: a script that uses one
//! fails loudly instead of being quietly ignored. A new API is a LAST-POSITION variant (ch15 §172).
//!
//! Revision History
//! - 2026-10-24T02:30:00Z @AI(typewright-v1 P1): NEW. Three APIs; `js_name`.
//! - 2026-10-24T02:45:00Z @AI(typewright-v1 P1): `ALL` and `from_js_name`, so an executor that keeps an
//!   effect in its own heap can read it back through the closed set and not through its own string match.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A way a script asks the page to navigate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavigationApi {
  /// `location.assign(url)`.
  Assign,
  /// `location.replace(url)`.
  Replace,
  /// `location.href = url`.
  HrefSet,
}

impl NavigationApi {
  /// Every API, in declaration order.
  pub const ALL: [NavigationApi; 3] = [
    NavigationApi::Assign,
    NavigationApi::Replace,
    NavigationApi::HrefSet,
  ];

  /// The API whose script spelling is `name`, if it is one of the closed set.
  ///
  /// ```
  /// let found =
  ///   typewright::domain::vectors::host::navigation_api::NavigationApi::from_js_name("location.assign");
  /// std::assert_eq!(
  ///   found,
  ///   std::option::Option::Some(
  ///     typewright::domain::vectors::host::navigation_api::NavigationApi::Assign
  ///   )
  /// );
  /// ```
  pub fn from_js_name(name: &str) -> std::option::Option<NavigationApi> {
    NavigationApi::ALL
      .into_iter()
      .find(|api| api.js_name() == name)
  }

  /// The API's name as a script spells it.
  ///
  /// ```
  /// std::assert_eq!(
  ///   typewright::domain::vectors::host::navigation_api::NavigationApi::Replace.js_name(),
  ///   "location.replace"
  /// );
  /// ```
  pub const fn js_name(self) -> &'static str {
    match self {
      NavigationApi::Assign => "location.assign",
      NavigationApi::Replace => "location.replace",
      NavigationApi::HrefSet => "location.href",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_api_names_its_spelling_and_no_two_share_one() {
    // Test: the three spellings, all distinct.
    // Justification: a host intercepts each navigation by this name and a vector asserts on it; two APIs
    // with one name would make a recorded effect ambiguous.
    let names = [
      super::NavigationApi::js_name(super::NavigationApi::Assign),
      super::NavigationApi::js_name(super::NavigationApi::Replace),
      super::NavigationApi::js_name(super::NavigationApi::HrefSet),
    ];
    std::assert_eq!(
      names,
      ["location.assign", "location.replace", "location.href"]
    );
  }

  #[test]
  fn every_api_is_found_by_its_own_name_and_nothing_else_is() {
    // Test: `from_js_name` returns each API for its `js_name`, and nothing for a near miss or the empty
    // string; `ALL` holds each API once.
    // Justification: an executor reads a recorded effect back through this; a name that matched the wrong
    // API, or a near miss that matched at all, would turn one recorded navigation into another.
    for api in super::NavigationApi::ALL {
      std::assert_eq!(
        super::NavigationApi::from_js_name(api.js_name()),
        std::option::Option::Some(api)
      );
    }
    for wrong in [
      "",
      "location",
      "Location.assign",
      "location.assign ",
      "location.reload",
    ] {
      std::assert_eq!(
        super::NavigationApi::from_js_name(wrong),
        std::option::Option::None,
        "{wrong:?}"
      );
    }
    let mut seen = std::vec::Vec::new();
    for api in super::NavigationApi::ALL {
      std::assert!(!seen.contains(&api));
      seen.push(api);
    }
  }
}
