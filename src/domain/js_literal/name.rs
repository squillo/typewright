//! `Name`: a checked name a program declares or reads, under one of the two identifier checks.
//!
//! `Ascii` holds a `JsIdent`, the narrow ASCII check every generated name has used; `Unicode` holds a
//! `UnicodeIdent`, for a name that needs letters beyond ASCII, which a caller has to choose (the owner's rulings,
//! 2026-11-13, and 2026-11-18, "A name enum per position"). `JsIdent` stays ASCII. Binding and reference
//! constructors accept `Into<Name>`. For a public field of type `Name`, pass `ident.into()`.
//!
//! ONE NAME, ONE TEXT. Equality and hashing are by text: a `Unicode` name whose text is ASCII is the same name
//! as the `Ascii` name of that text, because the two print the same program. The printer writes the text raw,
//! as it writes other non-ASCII text (the output is UTF-8; *The One Encoder*).
//!
//! A const, let, parameter, destructuring leaf or rest, for-of item and catch parameter can bind a `Name`.
//! `Reference::Name` reads or assigns one. Function, class and import names still take a `JsIdent`.
//! A future Python printer must account for NFKC normalization before accepting a Unicode name.
//!
//! Revision History
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): NEW.
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): document checked pattern names.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A declared or read name.
#[derive(Debug, Clone)]
pub enum Name {
  /// A name under the ASCII check.
  Ascii(crate::domain::js_literal::js_ident::JsIdent),
  /// A name under the Unicode check.
  Unicode(crate::domain::js_literal::unicode_ident::UnicodeIdent),
}

impl Name {
  /// The name's text.
  ///
  /// ```
  /// let ascii: typewright::domain::js_literal::name::Name =
  ///   typewright::domain::js_literal::js_ident::JsIdent::new("total")?.into();
  /// let unicode: typewright::domain::js_literal::name::Name =
  ///   typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("größe")?.into();
  /// std::assert_eq!((ascii.as_str(), unicode.as_str()), ("total", "größe"));
  /// # std::result::Result::<(), typewright::error::ident_error::IdentError>::Ok(())
  /// ```
  pub fn as_str(&self) -> &str {
    match self {
      Name::Ascii(name) => name.as_str(),
      Name::Unicode(name) => name.as_str(),
    }
  }
}

impl std::convert::From<crate::domain::js_literal::js_ident::JsIdent> for Name {
  fn from(name: crate::domain::js_literal::js_ident::JsIdent) -> Name {
    Name::Ascii(name)
  }
}

impl std::convert::From<crate::domain::js_literal::unicode_ident::UnicodeIdent> for Name {
  fn from(name: crate::domain::js_literal::unicode_ident::UnicodeIdent) -> Name {
    Name::Unicode(name)
  }
}

impl std::cmp::PartialEq for Name {
  fn eq(&self, other: &Name) -> bool {
    self.as_str() == other.as_str()
  }
}

impl std::cmp::Eq for Name {}

impl std::hash::Hash for Name {
  fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
    self.as_str().hash(state);
  }
}

/// A name equals the ASCII identifier of its text.
impl std::cmp::PartialEq<crate::domain::js_literal::js_ident::JsIdent> for Name {
  fn eq(&self, other: &crate::domain::js_literal::js_ident::JsIdent) -> bool {
    self.as_str() == other.as_str()
  }
}

impl std::fmt::Display for Name {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(self.as_str())
  }
}

#[cfg(test)]
mod tests {
  fn ascii(text: &str) -> super::Name {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(name) => super::Name::from(name),
      std::result::Result::Err(refusal) => std::panic!("{text:?}: {refusal}"),
    }
  }

  fn unicode(text: &str) -> super::Name {
    match crate::domain::js_literal::unicode_ident::UnicodeIdent::new(text) {
      std::result::Result::Ok(name) => super::Name::from(name),
      std::result::Result::Err(refusal) => std::panic!("{text:?}: {refusal}"),
    }
  }

  fn hashed(name: &super::Name) -> u64 {
    let mut state = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(name, &mut state);
    std::hash::Hasher::finish(&state)
  }

  #[test]
  fn each_check_converts_into_the_variant_that_holds_it() {
    // Test: a `JsIdent` converts to `Ascii` and a `UnicodeIdent` to `Unicode`, each keeping its text, which
    // `Display` writes.
    // Justification: the position keeps the caller's check; the printer and the digests read the text.
    std::assert!(std::matches!(ascii("total"), super::Name::Ascii(_)));
    std::assert!(std::matches!(unicode("größe"), super::Name::Unicode(_)));
    std::assert_eq!(unicode("größe").as_str(), "größe");
    std::assert_eq!(ascii("total").to_string(), "total");
    std::assert_eq!(unicode("größe").to_string(), "größe");
  }

  #[test]
  fn a_name_is_its_text_whichever_check_built_it() {
    // Test: the `Unicode` name `a` equals and hashes as the `Ascii` name `a` and equals the `JsIdent` `a`; two
    // different texts differ, in each variant and against a `JsIdent`.
    // Justification: one text is one program, so two model values for it would let a duplicate-name check pass
    // twice the same name and a scope miss a read of a declared one.
    std::assert_eq!(unicode("a"), ascii("a"));
    std::assert_eq!(hashed(&unicode("a")), hashed(&ascii("a")));
    std::assert_ne!(hashed(&unicode("größe")), hashed(&unicode("grosse")));
    std::assert_ne!(unicode("größe"), unicode("grosse"));
    std::assert_ne!(ascii("a"), ascii("b"));
    match crate::domain::js_literal::js_ident::JsIdent::new("a") {
      std::result::Result::Ok(a) => {
        std::assert!(unicode("a") == a);
        std::assert!(unicode("b") != a);
      }
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    }
  }
}
