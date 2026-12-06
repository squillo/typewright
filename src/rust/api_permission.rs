//! `ApiPermission`: an optional API permission `chrome.permissions.request` may ask for, as a closed set.
//!
//! Each permission is a variant with its manifest spelling, so a permission the consumer has not been given has no
//! spelling and there is no constructor from a string (pinned by `tests/ui`). Only `debugger` today.
//!
//! Revision History
//! - 2026-12-05T03:12:52Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and G8 "Guard NaN and blank (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An optional API permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiPermission {
  /// `debugger`: attach to a tab through the Chrome DevTools Protocol.
  Debugger,
}

impl ApiPermission {
  /// The manifest spelling.
  pub fn spelling(self) -> &'static str {
    match self {
      ApiPermission::Debugger => "debugger",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_permission_is_spelled_as_the_manifest_spells_it() {
    // Test: `Debugger` is `debugger`.
    // Justification: the spelling is what `chrome.permissions.request` matches against the manifest's optional
    // permissions; another spelling would ask for nothing, or for something else.
    std::assert_eq!(super::ApiPermission::Debugger.spelling(), "debugger");
  }
}
