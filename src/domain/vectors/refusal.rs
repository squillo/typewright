//! `Refusal`: something a script asked for that the executor declined, recorded in the outcome.
//!
//! An executor never satisfies a request by guessing: an unscripted fetch, an import nobody
//! declared and a host API nobody implemented are each refused, recorded here, and left for the
//! vector's expected outcome to name. A refusal the vector did not expect makes the outcome differ
//! from it, so a refusal is never a pass (typewright-v1 plan D8, D9). Closed, no `Other`; a new refusal is
//! a LAST-POSITION variant (the design book ch15 §172).
//!
//! A fetch refusal records the request's URL in the ONE spelling `FetchScript::answer` compared:
//! resolved against `HostLocation::href` and serialized (`FetchRow`'s URL contract), so a Boa
//! refusal and a browser refusal of one request are the same value.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `UnscriptedFetch`, `UnknownSpecifier`,
//!   `UnimplementedHostApi`, `UnknownFetchMethod`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): a fetch refusal's URL is the resolved,
//!   serialized URL `answer` compared (it read "as the script gave it").
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One request the executor declined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
  /// A `fetch` that matched no row of the session's `FetchScript`; it never reached a network.
  UnscriptedFetch {
    /// The request's method, normalized by `FetchMethod::from_request`.
    method: crate::domain::vectors::host::fetch_method::FetchMethod,
    /// The request's URL, resolved and serialized, exactly as `FetchScript::answer` compared it.
    url: std::string::String,
  },
  /// An `import` of a specifier the session declared no stub module for.
  UnknownSpecifier {
    /// The specifier as the importing script wrote it.
    specifier: std::string::String,
  },
  /// A host API the script touched that the executor does not implement. The set of APIs a script
  /// may touch is open, so the API is named by its JavaScript spelling (`IntersectionObserver`,
  /// `navigator.clipboard`), as the host-API census records it.
  UnimplementedHostApi {
    /// The API's JavaScript spelling.
    api: std::string::String,
  },
  /// A `fetch` whose method is outside the closed `FetchMethod` set, so no scripted row could
  /// ever match it; it never reached a network.
  UnknownFetchMethod {
    /// The method exactly as the script spelled it.
    method: std::string::String,
    /// The request's URL, resolved and serialized as for `UnscriptedFetch`.
    url: std::string::String,
  },
}
