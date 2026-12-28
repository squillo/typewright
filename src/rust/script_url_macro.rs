//! `script_url!`: the only implementation of the sealed `ScriptUrl`, checked when the consumer's crate is checked.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. Its unit test declares two sources through the macro, a plain one and one pinned to a digest holding `+` and `/`; being in the library, they make a check that refuses a sound source stop the library's own test build.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Declares a script source: the consumer's own type implements `ScriptUrl` with its URL and, optionally, its
/// SHA-384 digest. The macro also implements the trait's seal, and adds `const` items that run the loader's own
/// checks, so a source the loader would refuse fails `cargo check`, at this macro's line. The URL and the digest are
/// any constant `&'static str` expression: a literal, or a path to a constant.
///
/// ```
/// /// The widget vendor's SDK, pinned to the bytes it was reviewed at.
/// pub struct WidgetSource;
///
/// typewright::script_url! {
///   impl ScriptUrl for WidgetSource {
///     const URL = "https://scripts.example/v1/sdk.js";
///     const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
///   }
/// }
/// let program = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::SingleQuote,
///   |block| {
///     let ready = block.void_arrow(|_| std::result::Result::Ok(()))?;
///     block.load_script::<WidgetSource>(&ready)
///   },
/// )?;
/// let js = program.js().to_owned();
/// std::assert!(js.contains("typewright$script.integrity = 'sha384-"));
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
///
/// A source the loader would refuse, here one fetched over plain `http`, does not compile:
///
/// ```compile_fail,E0080
/// struct PlainSource;
///
/// typewright::script_url! {
///   impl ScriptUrl for PlainSource {
///     const URL = "http://scripts.example/v1/sdk.js";
///   }
/// }
/// ```
#[macro_export]
macro_rules! script_url {
  (
    impl ScriptUrl for $source:ty {
      const URL = $url:expr;
      $(const INTEGRITY = $integrity:expr;)?
    }
  ) => {
    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::script_url_seal::ScriptUrlSeal for $source {}

    impl $crate::rust::script_url::ScriptUrl for $source {
      const URL: &'static str = $url;
      $(
        const INTEGRITY: ::std::option::Option<&'static str> = ::std::option::Option::Some($integrity);
      )?
    }

    const _: () = ::std::assert!(
      $crate::__private::valid_script_url::valid_script_url(
        <$source as $crate::rust::script_url::ScriptUrl>::URL
      ),
      "script_url!: the URL is not an absolute HTTPS URL with an ASCII DNS host, an optional port and a path of \
       letters, digits and `/-._~` with no `.` or `..` segment"
    );

    const _: () = ::std::assert!(
      $crate::__private::valid_script_pin::valid_script_pin(
        <$source as $crate::rust::script_url::ScriptUrl>::INTEGRITY
      ),
      "script_url!: the integrity digest is not `sha384-` and the standard base64 of exactly 48 bytes"
    );
  };
}

#[cfg(test)]
mod tests {
  /// A source with no digest.
  struct Plain;

  crate::script_url! {
    impl ScriptUrl for Plain {
      const URL = "https://scripts.example/v1/sdk.js";
    }
  }

  /// A source pinned to the fixture digest, which holds both `+` and `/`.
  struct Pinned;

  crate::script_url! {
    impl ScriptUrl for Pinned {
      const URL = "https://scripts.example/v1/pinned.js";
      const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
    }
  }

  #[test]
  fn a_declared_source_carries_its_url_and_its_optional_digest() {
    // Test: `script_url!` gives each source the URL it was given, no digest when none was given, and the digest it was
    // given otherwise.
    // Justification: the loader prints exactly these constants; and these two declarations are checked when the
    // library's tests compile, so a check that refused a sound source would stop that build here, not in a later one.
    std::assert_eq!(
      <Plain as crate::rust::script_url::ScriptUrl>::URL,
      "https://scripts.example/v1/sdk.js"
    );
    std::assert_eq!(
      <Plain as crate::rust::script_url::ScriptUrl>::INTEGRITY,
      std::option::Option::None
    );
    std::assert_eq!(
      <Pinned as crate::rust::script_url::ScriptUrl>::URL,
      "https://scripts.example/v1/pinned.js"
    );
    std::assert_eq!(
      <Pinned as crate::rust::script_url::ScriptUrl>::INTEGRITY,
      std::option::Option::Some(
        "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu"
      )
    );
  }
}
