//! `Destructuring`: the checked pattern of a destructuring declaration (`stmt::Stmt::ConstPattern`,
//! `stmt::Stmt::LetPattern`).
//!
//! Built only by `Destructuring::new`, which refuses, in this order:
//!
//! - a bare name (`PrintError::NotAPattern`): that is a plain `const` or `let`, and one declaration has one
//!   spelling;
//! - an array pattern, at any depth, whose last element is a hole and which has no rest
//!   (`PrintError::TrailingHole`): it prints as `[a, , ]`, a trailing comma that is easy to misread, and a hole
//!   there binds nothing;
//! - a name bound twice anywhere in the pattern, rest names included (`PrintError::DuplicateBinding`, naming the
//!   second): a `const` or `let` that binds one name twice is an early SyntaxError.
//!
//! Defaults are expressions and are not checked here: one may read a name bound earlier in the same pattern, as
//! the language allows.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): NEW.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Destructuring` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `pattern` is at every vocabulary, for the generic printer and audit; `new` stays Page's.
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): compare pattern bindings by text across both name forms.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A pattern a destructuring declaration may bind.
#[derive(Debug, Clone, PartialEq)]
pub struct Destructuring<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The pattern, already checked: an object or an array pattern.
  pattern: crate::domain::ts_module::pattern::Pattern<V>,
}

impl Destructuring {
  /// `pattern` as a destructuring, or the first reason it cannot be one.
  ///
  /// ```
  /// let a = typewright::domain::js_literal::js_ident::JsIdent::new("a").unwrap();
  /// let pattern = typewright::domain::ts_module::pattern::Pattern::Array {
  ///   elements: std::vec![std::option::Option::Some(
  ///     typewright::domain::ts_module::pattern_element::PatternElement {
  ///       value: typewright::domain::ts_module::pattern::Pattern::Name(a.clone().into()),
  ///       default: std::option::Option::None,
  ///     },
  ///   )],
  ///   rest: std::option::Option::None,
  /// };
  /// std::assert!(typewright::domain::ts_module::destructuring::Destructuring::new(pattern).is_ok());
  /// let bare = typewright::domain::ts_module::pattern::Pattern::Name(a.into());
  /// std::assert!(typewright::domain::ts_module::destructuring::Destructuring::new(bare).is_err());
  /// ```
  pub fn new(
    pattern: crate::domain::ts_module::pattern::Pattern,
  ) -> std::result::Result<Destructuring, crate::error::print_error::PrintError> {
    if let crate::domain::ts_module::pattern::Pattern::Name(_) = pattern {
      return std::result::Result::Err(crate::error::print_error::PrintError::NotAPattern);
    }
    let mut names = std::vec::Vec::new();
    check(&pattern, &mut names)?;
    std::result::Result::Ok(Destructuring { pattern })
  }
}

impl<V: crate::domain::ts_module::vocabulary::Vocabulary> Destructuring<V> {
  /// The pattern.
  pub fn pattern(&self) -> &crate::domain::ts_module::pattern::Pattern<V> {
    &self.pattern
  }
}

/// Walks `pattern` in source order, refusing a trailing hole and a name already in `names`, which it extends.
fn check<'a>(
  pattern: &'a crate::domain::ts_module::pattern::Pattern,
  names: &mut std::vec::Vec<&'a crate::domain::js_literal::name::Name>,
) -> std::result::Result<(), crate::error::print_error::PrintError> {
  match pattern {
    crate::domain::ts_module::pattern::Pattern::Name(name) => bind(name, names),
    crate::domain::ts_module::pattern::Pattern::Object { properties, rest } => {
      for property in properties {
        check(&property.value, names)?;
      }
      match rest {
        std::option::Option::Some(rest) => bind(rest, names),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    }
    crate::domain::ts_module::pattern::Pattern::Array { elements, rest } => {
      if rest.is_none()
        && std::matches!(
          elements.last(),
          std::option::Option::Some(std::option::Option::None)
        )
      {
        return std::result::Result::Err(crate::error::print_error::PrintError::TrailingHole);
      }
      for element in elements.iter().flatten() {
        check(&element.value, names)?;
      }
      match rest {
        std::option::Option::Some(rest) => bind(rest, names),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    }
  }
}

/// Adds `name` to `names`, or refuses it when it is already there.
fn bind<'a>(
  name: &'a crate::domain::js_literal::name::Name,
  names: &mut std::vec::Vec<&'a crate::domain::js_literal::name::Name>,
) -> std::result::Result<(), crate::error::print_error::PrintError> {
  if names.contains(&name) {
    return std::result::Result::Err(crate::error::print_error::PrintError::DuplicateBinding {
      name: name.clone(),
    });
  }
  names.push(name);
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  type Pattern = crate::domain::ts_module::pattern::Pattern;
  type Refusal = crate::error::print_error::PrintError;

  fn ident(text: &str) -> crate::domain::js_literal::name::Name {
    crate::domain::js_literal::js_ident::JsIdent::new(text)
      .unwrap()
      .into()
  }

  fn name(text: &str) -> Pattern {
    Pattern::Name(ident(text))
  }

  fn element(
    value: Pattern,
  ) -> std::option::Option<crate::domain::ts_module::pattern_element::PatternElement> {
    std::option::Option::Some(crate::domain::ts_module::pattern_element::PatternElement {
      value,
      default: std::option::Option::None,
    })
  }

  fn property(
    key: &str,
    value: Pattern,
  ) -> crate::domain::ts_module::pattern_property::PatternProperty {
    crate::domain::ts_module::pattern_property::PatternProperty {
      key: crate::domain::ts_module::member_name::MemberName::new(key).unwrap(),
      value,
      default: std::option::Option::None,
    }
  }

  fn array(
    elements: std::vec::Vec<
      std::option::Option<crate::domain::ts_module::pattern_element::PatternElement>,
    >,
    rest: std::option::Option<&str>,
  ) -> Pattern {
    Pattern::Array {
      elements,
      rest: rest.map(ident),
    }
  }

  fn object(
    properties: std::vec::Vec<crate::domain::ts_module::pattern_property::PatternProperty>,
    rest: std::option::Option<&str>,
  ) -> Pattern {
    Pattern::Object {
      properties,
      rest: rest.map(ident),
    }
  }

  #[test]
  fn object_and_array_patterns_are_kept_as_given() {
    // Test: an empty object, an empty array, a nested object holding an array with a leading and an inner hole and
    // a rest, and an array whose hole stands before its rest are each built and keep their pattern.
    // Justification: a hole that is not last, a key that is a reserved word and an empty pattern are all valid
    // declarations, so none may be refused.
    for pattern in [
      object(std::vec![], std::option::Option::None),
      array(std::vec![], std::option::Option::None),
      object(
        std::vec![
          property("default", name("chosen")),
          property(
            "list",
            array(
              std::vec![
                std::option::Option::None,
                element(name("a")),
                std::option::Option::None,
                element(name("b"))
              ],
              std::option::Option::Some("more")
            )
          ),
        ],
        std::option::Option::Some("others"),
      ),
      array(
        std::vec![element(name("a")), std::option::Option::None],
        std::option::Option::Some("rest"),
      ),
    ] {
      std::assert_eq!(
        super::Destructuring::new(pattern.clone()).map(|built| built.pattern().clone()),
        std::result::Result::Ok(pattern)
      );
    }
  }

  #[test]
  fn a_bare_name_a_trailing_hole_and_a_name_bound_twice_are_refused() {
    // Test: a bare name is `NotAPattern`; a trailing hole at the top and inside a nested array with no rest is
    // `TrailingHole`; a name bound twice, in two properties, in an element and a rest, and in an object rest and a
    // nested element, is `DuplicateBinding` naming it. Each message names what it refuses.
    // Justification: a bare name is a plain declaration; a trailing hole prints a trailing comma and binds nothing;
    // a repeated name is an early SyntaxError in a `const` or `let`.
    std::assert_eq!(
      super::Destructuring::new(name("a")),
      std::result::Result::Err(Refusal::NotAPattern)
    );
    for trailing in [
      array(
        std::vec![element(name("a")), std::option::Option::None],
        std::option::Option::None,
      ),
      object(
        std::vec![property(
          "list",
          array(
            std::vec![std::option::Option::None],
            std::option::Option::None
          )
        )],
        std::option::Option::None,
      ),
    ] {
      std::assert_eq!(
        super::Destructuring::new(trailing),
        std::result::Result::Err(Refusal::TrailingHole)
      );
    }
    for twice in [
      object(
        std::vec![property("x", name("a")), property("y", name("a"))],
        std::option::Option::None,
      ),
      array(
        std::vec![element(name("a"))],
        std::option::Option::Some("a"),
      ),
      object(
        std::vec![property(
          "x",
          array(std::vec![element(name("a"))], std::option::Option::None)
        )],
        std::option::Option::Some("a"),
      ),
    ] {
      std::assert_eq!(
        super::Destructuring::new(twice),
        std::result::Result::Err(Refusal::DuplicateBinding { name: ident("a") })
      );
    }
    std::assert!(
      Refusal::DuplicateBinding { name: ident("a") }
        .to_string()
        .contains("`a`")
    );
    std::assert!(Refusal::TrailingHole.to_string().contains("hole"));
    std::assert!(Refusal::NotAPattern.to_string().contains("pattern"));
  }

  #[test]
  fn duplicate_names_include_unicode_rest_targets() {
    // Test: both forms of an ASCII name collide, and a Unicode leaf collides with a Unicode rest.
    // Justification: any two bindings with identical printed text are an early syntax error.
    for text in ["a", "π"] {
      let unicode: crate::domain::js_literal::name::Name =
        crate::domain::js_literal::unicode_ident::UnicodeIdent::new(text)
          .unwrap()
          .into();
      let first = if text.is_ascii() {
        ident(text)
      } else {
        unicode.clone()
      };
      let pattern = Pattern::Array {
        elements: vec![element(Pattern::Name(first))],
        rest: Some(unicode.clone()),
      };
      std::assert_eq!(
        super::Destructuring::new(pattern),
        Err(Refusal::DuplicateBinding { name: unicode })
      );
    }
  }
}
