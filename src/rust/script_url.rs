//! A script source whose URL is fixed by a Rust associated constant.
//!
//! Revision History
//! - 2026-11-28T21:07:03Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Associated constant for a script source.
//! - 2026-11-29T01:02:50Z @AI(typewright-v1 CRIT-1 integrity, on the owner's ruling "Optional SHA-384 (Recommended)"): the optional `INTEGRITY` digest, appended last, defaulting to `None`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): sealed by `__private::script_url_seal::ScriptUrlSeal`; `script_url!` is its only implementation, and both doctests declare their source with it. A malformed digest fails `cargo check` (`BuildError::InvalidScriptIntegrity` is gone).
//! - 2026-12-22T02:21:44Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): the example declares `Widget` for `InPage` in its type, and `Widget::function` takes its name alone (census mechanism D).
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A consumer type that authorizes one script source. The loader accepts
/// absolute HTTPS URLs with an ASCII DNS host, optional port and an unescaped path.
/// Each path segment may contain letters, digits, hyphens, underscores, periods and tildes.
/// The loader refuses dot segments, IDNA labels, queries, fragments and credentials.
///
/// The trait is sealed: `script_url!` is its only implementation. The macro checks the URL and the optional
/// digest in a `const` item of the consumer's crate, so a source the loader would refuse fails `cargo check` at
/// the macro's line; an `impl` written by hand does not compile.
///
/// In a browser with Trusted Types, the document must allow the policy
/// `typewright-script-url`. The policy accepts this script's listed URLs. A policy
/// refusal propagates. The callback runs on the element's load event.
///
/// ```
/// struct WidgetSource;
/// typewright::script_url! {
///   impl ScriptUrl for WidgetSource {
///     const URL = "https://scripts.example/v1/sdk.js";
///   }
/// }
/// type Widget = typewright::rust::foreign_global::ForeignGlobal<
///   typewright::rust::fn1::Fn1<typewright::rust::ts_string::TsString, typewright::rust::ts_void::TsVoid>,
///   typewright::rust::in_page::InPage,
/// >;
/// let widget = Widget::function("Widget")?;
/// let program = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::SingleQuote,
///   |block| {
///     let ready = block.void_arrow(|block| {
///       let call = block.foreign_call(&widget, &block.string("ready"))?;
///       block.run(&call)
///     })?;
///     block.load_script::<WidgetSource>(&ready)
///   },
/// )?;
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
pub trait ScriptUrl: crate::__private::script_url_seal::ScriptUrlSeal {
  /// The exact URL assigned to the private script element.
  const URL: &'static str;

  /// An optional subresource-integrity digest of the script: `sha384-` and the base64 of 48 bytes. With one, the
  /// loader sets the element's `integrity` to it and its `crossOrigin` to `'anonymous'` (a cross-origin digest
  /// needs CORS) before its source, so a browser that fetches different bytes refuses to run them. `None`, the
  /// default, leaves the load as it was: some hosts serve a script that changes and cannot be pinned.
  /// `script_url!` writes it from `const INTEGRITY = "sha384-...";`, and a malformed digest fails `cargo check`.
  ///
  /// ```
  /// struct PinnedSource;
  /// typewright::script_url! {
  ///   impl ScriptUrl for PinnedSource {
  ///     const URL = "https://scripts.example/v1/sdk.js";
  ///     const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
  ///   }
  /// }
  /// let program = typewright::rust::script::Script::iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |block| {
  ///     let ready = block.void_arrow(|_| std::result::Result::Ok(()))?;
  ///     block.load_script::<PinnedSource>(&ready)
  ///   },
  /// )?;
  /// let js = program.js().to_owned();
  /// std::assert!(js.contains("typewright$script.crossOrigin = 'anonymous';"));
  /// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
  /// ```
  const INTEGRITY: std::option::Option<&'static str> = std::option::Option::None;
}
