//! `JsIdent`: the one validated JavaScript identifier every generated VALUE binding and path uses.
//!
//! A generated identifier is ASCII (`[A-Za-z_$][A-Za-z0-9_$]*`), is not a strict-mode reserved
//! word (`reserved_words`), and is not one of the three non-configurable globals a classic script
//! cannot declare at top level (`restricted_globals`: `undefined`, `NaN`, `Infinity`). JavaScript
//! admits far more (Unicode letters, escapes), but a generator never needs them, and the narrow set
//! is what makes a printed name byte-stable and impossible to confuse with a look-alike. The check
//! runs once, at construction; a `JsIdent` that exists is valid as a VALUE binding (a variable, a
//! function, a parameter, a property-path segment) in a classic script and in a module
//! (the design book ch15 §527, `JsIdent` "validated at construction"; ch15 §151, emitted identifiers
//! are a projection contract).
//!
//! A `JsIdent` is NOT thereby a valid TypeScript declared-TYPE name. TypeScript also refuses its
//! predefined type names as a class, interface, enum or type-alias name (TS2414, TS2427, TS2431,
//! TS2457: `any`, `unknown`, `never`, `number`, `bigint`, `boolean`, `string`, `symbol`, `void`,
//! `object`, `undefined`; `checkTypeNameIsReserved` in TypeScript 5.9.3's `lib/typescript.js`).
//! That refusal is M1B's, in `domain::ts_module::types` (a `TsTypeName` over `JsIdent`, or a
//! LAST-POSITION `IdentError` variant), never a second identifier validator. Per the 2026-10-15
//! boundary row of §527 (UCE-JOINT question 8), the nlang_x engine's TypeScript target validates
//! value bindings through this type and type names through M1B's.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `JsIdent::new`, `as_str`, `Display`, `HexValueItem`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the three restricted globals are refused
//!   (`IdentError::RestrictedGlobal`); the contract is narrowed to value bindings, and the TypeScript
//!   declared-type-name refusal is named as M1B's.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-10-24T19:50:00Z @AI(typewright-v1 P1): crate-private `document()`, the fixed name the typed
//!   `document.write` sink prints; a test pins it equal to `new("document")`.
//! - 2026-11-18T19:20:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Reserve the name"): `typewright$html` refused (`GeneratorName`); `trusted_html_wrapper`, crate-private, builds it for the printer.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types): `fixed`, crate-private, for a name the printer writes itself; a debug build asserts it passes `check`.
//! - 2026-11-18T20:17:37Z @AI(typewright-v1 TW-11, Trusted Types): two tests for `fixed`: it holds its text, and a debug build refuses an invalid name.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): crate-private `document()` and its test deleted with the `document.write` sink write, their one user.
//! - 2026-11-28T21:14:17Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Build a generator binding only from its closed name set.
//! - 2026-12-03T21:27:02Z @AI(typewright-v1 G7, on the owner's ruling "typewright$ prefix (Recommended)"): Reserve the helper namespace for generated bindings.
//! - 2026-12-03T23:17:40Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Reserve range operand bindings in the generator namespace.
//! - 2026-12-05T03:20:01Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `held_temporary`, appended last: the private name of a value `Block::json_object_of_keys` reads once per key.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T16:58:01Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): `export_temporary`, appended last: the private name of one export in a contract's declaration file (`rust::contract_declaration`).
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `arguments`, appended last, crate-private: the name a `function` body's own arguments object is read by; a test, appended last.

/// A JavaScript identifier that passed the generator's check: ASCII, well-formed, not reserved, not
/// a restricted global.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JsIdent {
  /// The identifier text, already checked.
  text: std::string::String,
}

impl JsIdent {
  /// Checks `candidate` and returns it as an identifier, or the first reason it cannot be one.
  ///
  /// ```
  /// let name = typewright::domain::js_literal::js_ident::JsIdent::new("applyStep");
  /// std::assert_eq!(name.map(|ident| ident.to_string()), std::result::Result::Ok("applyStep".to_string()));
  /// std::assert!(typewright::domain::js_literal::js_ident::JsIdent::new("class").is_err());
  /// ```
  pub fn new(
    candidate: &str,
  ) -> std::result::Result<JsIdent, crate::error::ident_error::IdentError> {
    check(candidate)?;
    std::result::Result::Ok(JsIdent {
      text: std::string::String::from(candidate),
    })
  }

  /// A name the printer writes itself (the Trusted Types prelude's `policy`, `html`, `trustedTypes`), fixed in
  /// the source. Crate-private; every such name must pass `new`, which a debug build asserts each time one is
  /// built (the prelude's tests build every one).
  pub(crate) fn fixed(text: &'static str) -> JsIdent {
    std::debug_assert!(check(text).is_ok(), "{text:?} is not a valid identifier");
    JsIdent {
      text: std::string::String::from(text),
    }
  }

  /// The printer's Trusted Types wrapper (`trusted_html_wrapper`), which `new` refuses so that no model code can
  /// spell it. Crate-private: only the printer builds it, and no public function returns a value holding it.
  pub(crate) fn trusted_html_wrapper() -> JsIdent {
    Self::generated(crate::domain::js_literal::generator_name::GeneratorName::Html)
  }

  /// A generator-owned binding. No caller can supply arbitrary text.
  pub(crate) fn generated(name: crate::domain::js_literal::generator_name::GeneratorName) -> Self {
    Self {
      text: name.text().to_owned(),
    }
  }

  /// The identifier text.
  pub fn as_str(&self) -> &str {
    &self.text
  }
  /// The number guard's private lexical name.
  pub(crate) fn number_temporary(index: u64) -> Self {
    Self {
      text: format!("typewright$number{index}"),
    }
  }
  /// A checked data-model spelling in the generator namespace.
  pub(crate) fn decoder(spelling: &str) -> Result<Self, crate::error::ident_error::IdentError> {
    let component = Self::new(&format!("decode${spelling}"))?;
    Ok(Self {
      text: format!("typewright${}", component.as_str()),
    })
  }
}

impl std::fmt::Display for JsIdent {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(&self.text)
  }
}

impl hexser::HexValueItem for JsIdent {
  fn validate(&self) -> hexser::HexResult<()> {
    match check(&self.text) {
      std::result::Result::Ok(()) => std::result::Result::Ok(()),
      std::result::Result::Err(refusal) => {
        std::result::Result::Err(hexser::Hexserror::validation(&refusal.to_string()))
      }
    }
  }
}

/// The one identifier check: the first rule `candidate` breaks, in a fixed order.
fn check(candidate: &str) -> std::result::Result<(), crate::error::ident_error::IdentError> {
  let mut chars = candidate.char_indices();
  let first = match chars.next() {
    std::option::Option::Some((_, ch)) => ch,
    std::option::Option::None => {
      return std::result::Result::Err(crate::error::ident_error::IdentError::Empty);
    }
  };
  if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
    return std::result::Result::Err(crate::error::ident_error::IdentError::InvalidStart {
      ident: std::string::String::from(candidate),
      found: first,
    });
  }
  if let std::option::Option::Some((index, found)) =
    chars.find(|(_, ch)| !(ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '$'))
  {
    return std::result::Result::Err(crate::error::ident_error::IdentError::InvalidCharacter {
      ident: std::string::String::from(candidate),
      found,
      index,
    });
  }
  if crate::domain::js_literal::reserved_words::RESERVED_WORDS.contains(&candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::ReservedWord {
      ident: std::string::String::from(candidate),
    });
  }
  if crate::domain::js_literal::restricted_globals::RESTRICTED_GLOBALS.contains(&candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::RestrictedGlobal {
      ident: std::string::String::from(candidate),
    });
  }
  if crate::domain::js_literal::generator_name::GeneratorName::reserved(candidate) {
    return std::result::Result::Err(crate::error::ident_error::IdentError::GeneratorName {
      ident: std::string::String::from(candidate),
    });
  }
  std::result::Result::Ok(())
}

#[cfg(feature = "dom-core")]
impl JsIdent {
  /// A private binding holding a range operand, unique in the script's declaration sequence.
  pub(crate) fn range_temporary(index: u32) -> Self {
    Self {
      text: format!("typewright$range{index}"),
    }
  }
}

impl JsIdent {
  /// A private binding holding a value a typed builder reads more than once, in the generator namespace.
  pub(crate) fn held_temporary(index: u64) -> Self {
    Self {
      text: format!("typewright$held{index}"),
    }
  }

  /// The private name a module declaration file gives its `index`-th export before `export { … as name }` names
  /// it, in the generator namespace.
  pub(crate) fn export_temporary(index: usize) -> Self {
    Self {
      text: format!("typewright$export{index}"),
    }
  }

  /// `arguments`, the name a `function`'s own arguments object is read by, which `new` refuses since strict mode
  /// forbids binding it. Crate-private: only `Gap::void_function` and its siblings build it, for the handle they give a
  /// `function` body, and nothing declares it.
  pub(crate) fn arguments() -> Self {
    Self {
      text: std::string::String::from("arguments"),
    }
  }
}
#[cfg(test)]
mod tests {
  #[test]
  fn fixed_holds_the_text_it_was_given() {
    // Test: `fixed("trustedTypes")` holds `trustedTypes`.
    // Justification: the printer spells its own fixed names (the Trusted Types prelude's) through `fixed`; a
    // constructor that held other text would print a different program than the one stated in the book.
    std::assert_eq!(
      super::JsIdent::fixed("trustedTypes").as_str(),
      "trustedTypes"
    );
  }

  #[cfg(debug_assertions)]
  #[test]
  #[should_panic(expected = "is not a valid identifier")]
  fn fixed_refuses_an_invalid_name_in_a_debug_build() {
    // Test: `fixed("if")`, a reserved word, panics in a debug build.
    // Justification: `fixed` skips the refusal a caller would handle, because the printer's own names are
    // constants; the debug check is what keeps a typo in one from printing an invalid program.
    let _ = super::JsIdent::fixed("if");
  }

  #[test]
  fn well_formed_names_are_accepted_verbatim() {
    // Test: letters, digits, `_` and `$` in the allowed positions construct and print unchanged.
    // Justification: the printer writes `as_str` as is; any rewrite would break byte identity.
    for name in [
      "a",
      "_private",
      "$el",
      "camelCase2",
      "A_B$9",
      "async",
      "of",
      "globalThis",
    ] {
      let ident = super::JsIdent::new(name);
      std::assert_eq!(
        ident.map(|value| value.to_string()),
        std::result::Result::Ok(name.to_string())
      );
    }
  }

  #[test]
  fn each_rule_has_its_own_refusal() {
    // Test: empty, bad start, bad later character, reserved word and restricted global each map to
    // their variant.
    // Justification: the refusal must say WHICH rule broke so the caller can fix the right thing.
    std::assert_eq!(
      super::JsIdent::new(""),
      std::result::Result::Err(crate::error::ident_error::IdentError::Empty)
    );
    std::assert_eq!(
      super::JsIdent::new("9lives"),
      std::result::Result::Err(crate::error::ident_error::IdentError::InvalidStart {
        ident: std::string::String::from("9lives"),
        found: '9',
      })
    );
    std::assert_eq!(
      super::JsIdent::new("a-b"),
      std::result::Result::Err(crate::error::ident_error::IdentError::InvalidCharacter {
        ident: std::string::String::from("a-b"),
        found: '-',
        index: 1,
      })
    );
    std::assert_eq!(
      super::JsIdent::new("return"),
      std::result::Result::Err(crate::error::ident_error::IdentError::ReservedWord {
        ident: std::string::String::from("return"),
      })
    );
  }

  #[test]
  fn the_three_restricted_globals_are_refused() {
    // Test: `undefined`, `NaN` and `Infinity` are each refused as a restricted global; a case
    // variant is not.
    // Justification: a top-level `let`/`const`/`class` of one throws in a classic script, so a
    // `JsIdent` that exists could not be declared; matching is case-sensitive, as JavaScript's is.
    for name in ["undefined", "NaN", "Infinity"] {
      std::assert_eq!(
        super::JsIdent::new(name),
        std::result::Result::Err(crate::error::ident_error::IdentError::RestrictedGlobal {
          ident: std::string::String::from(name),
        })
      );
    }
    std::assert!(super::JsIdent::new("Undefined").is_ok());
  }

  #[test]
  fn non_ascii_and_markup_characters_are_refused() {
    // Test: a Unicode letter, a space, a dot and a `<` are each refused.
    // Justification: the narrow ASCII set is what keeps a printed name byte-stable and markup-free.
    for name in ["caf\u{e9}", "a b", "a.b", "a<b", "\u{3bb}"] {
      std::assert!(
        super::JsIdent::new(name).is_err(),
        "{name:?} must be refused"
      );
    }
  }

  #[test]
  fn validate_agrees_with_construction() {
    // Test: hexser's `validate` passes for a constructed identifier.
    // Justification: the HexValueItem contract must restate the constructor's invariant, never a second rule.
    let ident = super::JsIdent::new("ok");
    std::assert!(ident.is_ok_and(|value| hexser::HexValueItem::validate(&value).is_ok()));
  }

  #[test]
  fn the_arguments_name_is_built_only_by_the_crate_and_refused_to_new() {
    // Test: `arguments()` holds the text `arguments`, and `new("arguments")` is refused as a reserved word.
    // Justification: a function body's own `arguments` must print by that name, and since no checked name can be
    // `arguments`, no declaration of the script can hold it, which is what lets `Block::forward` tell an outer
    // function's `arguments` by its name.
    std::assert_eq!(super::JsIdent::arguments().as_str(), "arguments");
    std::assert_eq!(
      super::JsIdent::new("arguments"),
      std::result::Result::Err(crate::error::ident_error::IdentError::ReservedWord {
        ident: std::string::String::from("arguments"),
      })
    );
  }
}
