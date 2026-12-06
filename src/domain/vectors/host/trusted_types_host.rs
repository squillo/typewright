//! `TrustedTypesHost`: whether the session's document has Trusted Types, and enforces them.
//!
//! The printer wraps every HTML sink write in `typewright$html`, which asks `trustedTypes.createPolicy` for the
//! policy `typewright` when the page has `trustedTypes`, and passes the string through when it does not. the owner's
//! ruling "Per-script, closure-held" set the policy name, the header and the test: "the harness gets a fake
//! trustedTypes and both paths run". This type names the two paths, in the core like every host type, so every
//! executor realizes the same pair:
//!
//! - `Absent`: no `trustedTypes` global, which is what an engine without the API has. A string reaches a sink as it is.
//! - `Enforcing`: a document served with `Content-Security-Policy: require-trusted-types-for 'script';
//!   trusted-types typewright 'allow-duplicates'`. The factory admits only the policy name `POLICY`, as often as it
//!   is asked, and an HTML sink refuses anything that is not a `TrustedHTML` its policies made.
//!
//! Revision History
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether the host's document has Trusted Types, and enforces them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrustedTypesHost {
  /// No `trustedTypes` global: a string reaches an HTML sink as it is.
  Absent,
  /// `trustedTypes` admits the one policy `POLICY` (duplicates allowed), and an HTML sink refuses anything but a
  /// `TrustedHTML` one of those policies made.
  Enforcing,
}

impl TrustedTypesHost {
  /// Both hosts, absent first: the two paths a sink-holding vector runs under.
  pub const ALL: [TrustedTypesHost; 2] = [TrustedTypesHost::Absent, TrustedTypesHost::Enforcing];

  /// The one policy name the enforcing host admits, the name in its `trusted-types` directive and the name the
  /// printed prelude asks for.
  pub const POLICY: &str = "typewright";
}

#[cfg(test)]
mod tests {
  #[test]
  fn all_holds_each_host_once_absent_first() {
    // Test: `ALL` is `[Absent, Enforcing]`, and an exhaustive match finds each variant in it.
    // Justification: a vector that runs "both paths" iterates `ALL`. A new variant left out of it would be a
    // host no vector runs, and the match makes that a compile error here first.
    for host in super::TrustedTypesHost::ALL {
      match host {
        super::TrustedTypesHost::Absent | super::TrustedTypesHost::Enforcing => {}
      }
    }
    std::assert_eq!(
      super::TrustedTypesHost::ALL,
      [
        super::TrustedTypesHost::Absent,
        super::TrustedTypesHost::Enforcing
      ]
    );
  }

  #[test]
  fn the_policy_is_the_name_the_directive_lists() {
    // Test: `POLICY` is `typewright`.
    // Justification: the header the owner ruled lists `trusted-types typewright`, and a browser refuses a policy the
    // directive does not list. The prelude and the host must ask for the same name.
    std::assert_eq!(super::TrustedTypesHost::POLICY, "typewright");
  }
}
