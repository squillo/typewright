//! `ExtensionUrl`: the URL of a file inside the extension's own package, as `chrome.runtime.getURL(path)` makes it.
//!
//! SEALED: the one way to make one is `ExtensionUrl::get_url`, whose path is a `StaticPath` constant. There is no
//! public field, no `From<String>` and no other constructor (a struct literal is refused outside this module,
//! pinned by `tests/ui`), so the value always prints as `chrome.runtime.getURL('<constant>')` and never as a string
//! the program computed. It is a dynamic import's specifier (`ImportSpecifier::extension_url`).
//!
//! It reads the global `chrome`. The body model does not check scope: a program that declares its own `chrome`
//! binding changes what the call reads. `compile_for_environment` audits the read as any `chrome.runtime` chain.
//!
//! Revision History
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `chrome.runtime.getURL(path)`, its path a compile-time constant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionUrl {
  /// The path inside the package, from a `StaticPath` constant.
  path: &'static str,
}

impl ExtensionUrl {
  /// `chrome.runtime.getURL(P::PATH)`.
  ///
  /// ```
  /// struct Shim;
  /// impl typewright::domain::ts_module::static_path::StaticPath for Shim {
  ///   const PATH: &'static str = "wasm/shim.js";
  /// }
  /// let url = typewright::domain::ts_module::extension_url::ExtensionUrl::get_url::<Shim>();
  /// std::assert_eq!(url.path(), "wasm/shim.js");
  /// ```
  pub fn get_url<P: crate::domain::ts_module::static_path::StaticPath>() -> ExtensionUrl {
    ExtensionUrl { path: P::PATH }
  }

  /// The path inside the package.
  pub fn path(&self) -> &'static str {
    self.path
  }
}

#[cfg(test)]
mod tests {
  struct Shim;

  impl crate::domain::ts_module::static_path::StaticPath for Shim {
    const PATH: &'static str = "wasm/shim.js";
  }

  #[test]
  fn the_url_holds_the_constant_path() {
    // Test: the URL minted from a `StaticPath` holds that path, and two mints of one path are equal.
    // Justification: the printer spells the path from this value; a URL holding another path would load another
    // file.
    let url = super::ExtensionUrl::get_url::<Shim>();
    std::assert_eq!(url.path(), "wasm/shim.js");
    std::assert_eq!(url, super::ExtensionUrl::get_url::<Shim>());
  }
}
