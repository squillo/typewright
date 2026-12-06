//! `MemberName`: the checked name after a `.` in a member access, which may be a reserved word.
//!
//! JavaScript reads `promise.catch` and `element.default` with no complaint: the name after a `.`
//! is an IdentifierName, which admits the reserved words a binding may not be (ECMA-262
//! MemberExpression `. IdentifierName`). `JsIdent` is the one identifier check and is deliberately
//! narrower (a VALUE binding), so it refuses `catch`; `domain::vectors::global_path` names the fix
//! for a member that needs one as "a LAST-POSITION widening with its own type", and this is that
//! type. It is NOT a second validator: `new` asks `JsIdent::new` and reads its verdict, accepting
//! exactly the two refusals that are about binding (a reserved word, a restricted global) and
//! passing every refusal about the name's shape (empty, a bad first or later character) through
//! unchanged. The match is exhaustive over `IdentError`, so a new LAST-POSITION refusal there must
//! be classified here before the crate compiles.
//!
//! Language-neutral (the owner's F3): the Python printer (W5-HERMES) refuses its own keywords as
//! attribute names; nothing here is TypeScript-only.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. `MemberName::new`, `as_str`, `Display`.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-10-24T19:45:00Z @AI(typewright-v1 P1): `new` refuses the three HTML sink names (`HtmlSinkName`), so a
//!   sink is written only through `HtmlSinkWrite`; `sink` is the crate-private bypass that node prints through,
//!   and `shaped` is the shape check without the refusal (an object literal's key defines, it does not access).
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): `shaped`'s match names the four new `IdentError` variants (carried through; `JsIdent::new` never returns them).
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): `shaped`'s match names `KeyIsAName` (carried through; `JsIdent::new` never returns it).
//! - 2026-11-18T19:20:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Reserve the name"): `GeneratorName` is a binding refusal, so a member `.typewright$html` is accepted.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types): `fixed`, crate-private, for a member name the printer writes itself; a debug build asserts it passes `new`.
//! - 2026-11-18T20:17:37Z @AI(typewright-v1 TW-11, Trusted Types): two tests for `fixed`: it holds its text, and a debug build refuses an invalid name.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): `new` refuses every name of `html_sink_names::HTML_SINK_NAMES`, still as `HtmlSinkName`: the five `HtmlSinkApi::member_names` gave (now deleted) and `setHTMLUnsafe`, `parseHTMLUnsafe`, `createContextualFragment`, `parseFromString`, `srcdoc` and `execCommand`; a test, appended last, pins the six.
//! - 2026-11-29T17:33:35Z @AI(typewright-v1 FU, on the owner's ruling "Intersect with TS 6.0.3"): Carry the Unicode scanner refusal through the exhaustive match.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A name that may follow `.` in a member access: `JsIdent`'s shape, reserved words allowed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemberName {
  /// The name text, already checked.
  text: std::string::String,
}

impl MemberName {
  /// Refuses a name of `html_sink_names::HTML_SINK_NAMES` with `HtmlSinkName`; otherwise checks `candidate`
  /// through the one identifier check and returns it as a member name, or the shape refusal that check gave.
  ///
  /// ```
  /// let name = typewright::domain::ts_module::member_name::MemberName::new("catch")?;
  /// std::assert_eq!(name.as_str(), "catch");
  /// std::assert!(typewright::domain::ts_module::member_name::MemberName::new("a-b").is_err());
  /// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
  /// ```
  pub fn new(
    candidate: &str,
  ) -> std::result::Result<MemberName, crate::error::ident_error::IdentError> {
    if crate::domain::ts_module::html_sink_names::HTML_SINK_NAMES.contains(&candidate) {
      return std::result::Result::Err(crate::error::ident_error::IdentError::HtmlSinkName {
        ident: std::string::String::from(candidate),
      });
    }
    MemberName::shaped(candidate)
  }

  /// The shape check alone, without the HTML sink refusal: is `candidate` an IdentifierName? For a use that
  /// DEFINES a property rather than accessing one (an object literal's key), where `{ innerHTML: 1 }` is an
  /// ordinary entry and must keep printing as a bare key. An access goes through `new`.
  pub(crate) fn shaped(
    candidate: &str,
  ) -> std::result::Result<MemberName, crate::error::ident_error::IdentError> {
    match crate::domain::js_literal::js_ident::JsIdent::new(candidate) {
      std::result::Result::Ok(ident) => std::result::Result::Ok(MemberName {
        text: std::string::String::from(ident.as_str()),
      }),
      std::result::Result::Err(
        crate::error::ident_error::IdentError::ReservedWord { .. }
        | crate::error::ident_error::IdentError::RestrictedGlobal { .. }
        // A member `.typewright$html` is a property, not the printer's wrapper binding.
        | crate::error::ident_error::IdentError::GeneratorName { .. },
      ) => std::result::Result::Ok(MemberName {
        text: std::string::String::from(candidate),
      }),
      std::result::Result::Err(
        refusal @ (crate::error::ident_error::IdentError::Empty
        | crate::error::ident_error::IdentError::InvalidStart { .. }
        | crate::error::ident_error::IdentError::InvalidCharacter { .. }
        | crate::error::ident_error::IdentError::HtmlSinkName { .. }
        // `JsIdent::new` never returns the `UnicodeIdent` refusals; they are carried through, like
        // every other refusal, so this match stays exhaustive and nothing is swallowed.
        | crate::error::ident_error::IdentError::UnicodeStart { .. }
        | crate::error::ident_error::IdentError::UnicodeCharacter { .. }
        | crate::error::ident_error::IdentError::HiddenCharacter { .. }
        | crate::error::ident_error::IdentError::NotNormalized { .. }
        // `JsIdent::new` never returns the index-key refusal either; carried through the same way.
        | crate::error::ident_error::IdentError::KeyIsAName { .. }
        | crate::error::ident_error::IdentError::PinnedCompilerCharacter { .. }),
      ) => std::result::Result::Err(refusal),
    }
  }

  /// A member name the printer writes itself (the Trusted Types prelude's `createHTML`, `createPolicy`), fixed
  /// in the source. Crate-private; a debug build asserts it passes `new`.
  pub(crate) fn fixed(name: &'static str) -> MemberName {
    std::debug_assert!(
      MemberName::new(name).is_ok(),
      "{name:?} is not a valid member name"
    );
    MemberName {
      text: std::string::String::from(name),
    }
  }

  /// The member name of an HTML sink, for the typed sink node alone: the one place the refusal in `new`
  /// is bypassed, because the node that takes a `TrustedHtml` is the one way to name a sink.
  pub(crate) fn sink(name: &'static str) -> MemberName {
    MemberName {
      text: std::string::String::from(name),
    }
  }

  /// The name text.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

impl std::fmt::Display for MemberName {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(&self.text)
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn fixed_holds_the_text_it_was_given() {
    // Test: `fixed("createPolicy")` holds `createPolicy`.
    // Justification: the printer spells its own fixed member names (the Trusted Types prelude's) through
    // `fixed`; a constructor that held other text would print a different program than the one stated.
    std::assert_eq!(
      super::MemberName::fixed("createPolicy").as_str(),
      "createPolicy"
    );
  }

  #[cfg(debug_assertions)]
  #[test]
  #[should_panic(expected = "is not a valid member name")]
  fn fixed_refuses_an_invalid_member_name_in_a_debug_build() {
    // Test: `fixed("innerHTML")`, an HTML sink name, panics in a debug build.
    // Justification: the debug check is what keeps a typo in one of the printer's constants from printing a
    // member the model itself refuses.
    let _ = super::MemberName::fixed("innerHTML");
  }

  #[test]
  fn binding_names_reserved_words_and_restricted_globals_are_member_names() {
    // Test: an ordinary name, the reserved words `catch`, `default` and `class`, and the restricted
    // global `NaN` each construct and print unchanged.
    // Justification: `promise.catch(…)` is the reason this type exists; a member named like a
    // restricted global is an ordinary property read.
    for name in ["play", "catch", "default", "class", "NaN", "$el", "_x9"] {
      std::assert_eq!(
        super::MemberName::new(name).map(|member| member.to_string()),
        std::result::Result::Ok(std::string::String::from(name))
      );
    }
  }

  #[test]
  fn shape_refusals_pass_through_unchanged() {
    // Test: empty, a bad first character and a bad later character are refused with exactly the
    // refusal `JsIdent` gives.
    // Justification: one identifier check; this type only reclassifies the binding refusals.
    for name in ["", "9lives", "a-b", "a.b", "a<b", "caf\u{e9}"] {
      let refusal = match crate::domain::js_literal::js_ident::JsIdent::new(name) {
        std::result::Result::Ok(_) => std::panic!("{name:?} must be refused"),
        std::result::Result::Err(refusal) => refusal,
      };
      std::assert_eq!(
        super::MemberName::new(name),
        std::result::Result::Err(refusal)
      );
    }
  }

  #[test]
  fn the_sink_names_are_refused_as_members_exactly() {
    // Test: `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `write` and `writeln` are refused with
    // `HtmlSinkName` naming the candidate; near-misses (another case, a suffix, a prefix, a neighbouring
    // property, `writeText`, `writer`) are ordinary member names.
    // Justification: the refusal must close the untyped door without closing any other. A match that
    // ignored case or took a prefix would refuse `innerHtml`, `innerHTMLx` or `writer`, which are different
    // properties. JavaScript property names are exact. `write` and `writeln` are refused for every receiver
    // on purpose: an alias hides the receiver, and no seam calls either.
    for name in [
      "innerHTML",
      "outerHTML",
      "insertAdjacentHTML",
      "write",
      "writeln",
    ] {
      std::assert_eq!(
        super::MemberName::new(name),
        std::result::Result::Err(crate::error::ident_error::IdentError::HtmlSinkName {
          ident: std::string::String::from(name)
        })
      );
    }
    for name in [
      "innerHtml",
      "INNERHTML",
      "innerHTMLx",
      "xinnerHTML",
      "inner",
      "textContent",
      "insertAdjacentText",
      "insertAdjacentElement",
      "writeText",
      "writer",
      "Write",
      "rewrite",
    ] {
      std::assert_eq!(
        super::MemberName::new(name).map(|member| member.to_string()),
        std::result::Result::Ok(std::string::String::from(name)),
        "{name:?}"
      );
    }
  }

  #[test]
  fn the_sink_constructor_is_the_one_bypass_and_keeps_the_name_verbatim() {
    // Test: `sink` returns a member that prints as the name it was given, for each of the three.
    // Justification: the typed sink node prints through this; if it altered the name the printed
    // program would write a different property than the one the model says it writes.
    for name in ["innerHTML", "outerHTML", "insertAdjacentHTML", "write"] {
      std::assert_eq!(super::MemberName::sink(name).as_str(), name);
    }
  }

  #[test]
  fn the_html_parsers_with_no_typed_door_are_refused_as_members_exactly() {
    // Test: `setHTMLUnsafe`, `parseHTMLUnsafe`, `createContextualFragment`, `parseFromString`, `srcdoc` and
    // `execCommand` are refused with `HtmlSinkName` naming the candidate; their neighbours (`setHTML`, `getHTML`,
    // `parseHTML`, `srcDoc`, `src`, `queryCommandState`, `parseFromStrings`) are ordinary member names.
    // Justification: each of the six parses a string as HTML and no typed node takes a `TrustedHtml` for it, so a
    // member access of one would hand the parser markup no check saw. The match is exact: `setHTML`, the sanitizing
    // setter, and `getHTML`, a serializer, are different properties.
    for name in [
      "setHTMLUnsafe",
      "parseHTMLUnsafe",
      "createContextualFragment",
      "parseFromString",
      "srcdoc",
      "execCommand",
    ] {
      std::assert_eq!(
        super::MemberName::new(name),
        std::result::Result::Err(crate::error::ident_error::IdentError::HtmlSinkName {
          ident: std::string::String::from(name)
        })
      );
    }
    for name in [
      "setHTML",
      "getHTML",
      "parseHTML",
      "srcDoc",
      "src",
      "queryCommandState",
      "parseFromStrings",
    ] {
      std::assert_eq!(
        super::MemberName::new(name).map(|member| member.to_string()),
        std::result::Result::Ok(std::string::String::from(name)),
        "{name:?}"
      );
    }
  }
}
