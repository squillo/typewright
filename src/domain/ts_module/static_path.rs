//! `StaticPath`: a path fixed when the Rust program is compiled, never a value computed when it runs.
//!
//! A consumer implements it on a type of its own, as it implements `rust::script_url::ScriptUrl`. The path is an
//! associated constant, so it is a constant expression: a `String` read at run time, a `format!` or a leaked box
//! cannot be it (the compiler refuses a non-`const` call in a constant, pinned by `tests/ui`). The dynamic import
//! (`import_specifier::ImportSpecifier`) and the extension URL (`extension_url::ExtensionUrl`) take their paths
//! from it alone, so no run-time string reaches `import()`.
//!
//! Revision History
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A path fixed at compile time.
///
/// ```
/// struct Shim;
/// impl typewright::domain::ts_module::static_path::StaticPath for Shim {
///   const PATH: &'static str = "wasm/shim.js";
/// }
/// std::assert_eq!(<Shim as typewright::domain::ts_module::static_path::StaticPath>::PATH, "wasm/shim.js");
/// ```
pub trait StaticPath {
  /// The path, written as the program writes it; the one encoder makes it safe to print.
  const PATH: &'static str;
}
