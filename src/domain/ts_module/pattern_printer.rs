//! A destructuring pattern printed: `{ a, b: c, d = 1, ...rest }` and `[a, , b = 1, ...rest]`.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). An object pattern has one space inside each
//! brace (`{}` when it is empty), as a type literal does, and an array pattern none, as an array literal does;
//! entries are joined by the one list separator, so a hole prints as nothing between two separators (`[, a]`,
//! `[a, , b]`). A property whose value is the name its key spells prints in the short form (`{ a }`, `{ a = 1 }`).
//! A default is any expression: every expression the model holds is at least an assignment expression, the
//! grammar a default takes, so none needs a group. A rest prints `...name` last.
//!
//! Revision History
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): NEW.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_pattern` and `print_default` take a pattern in any vocabulary; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): print the checked names of leaves and rest bindings.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `pattern`.
pub(crate) fn print_pattern<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  pattern: &crate::domain::ts_module::pattern::Pattern<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match pattern {
    crate::domain::ts_module::pattern::Pattern::Name(name) => writer.name(name),
    crate::domain::ts_module::pattern::Pattern::Object { properties, rest } => {
      writer.token(crate::domain::ts_module::token::Token::OpenBrace);
      if properties.is_empty() && rest.is_none() {
        writer.token(crate::domain::ts_module::token::Token::CloseBrace);
        return;
      }
      writer.space();
      for (index, property) in properties.iter().enumerate() {
        if index > 0 {
          writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
        }
        let short = std::matches!(
          &property.value,
          crate::domain::ts_module::pattern::Pattern::Name(name) if name.as_str() == property.key.as_str()
        );
        writer.member_name(&property.key);
        if !short {
          writer.token(crate::domain::ts_module::token::Token::Colon);
          writer.space();
          print_pattern(writer, &property.value, projection);
        }
        print_default(writer, property.default.as_ref(), projection);
      }
      print_rest(writer, rest.as_ref(), !properties.is_empty());
      writer.space();
      writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    }
    crate::domain::ts_module::pattern::Pattern::Array { elements, rest } => {
      writer.token(crate::domain::ts_module::token::Token::OpenBracket);
      for (index, element) in elements.iter().enumerate() {
        if index > 0 {
          writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
        }
        if let std::option::Option::Some(element) = element {
          print_pattern(writer, &element.value, projection);
          print_default(writer, element.default.as_ref(), projection);
        }
      }
      print_rest(writer, rest.as_ref(), !elements.is_empty());
      writer.token(crate::domain::ts_module::token::Token::CloseBracket);
    }
  }
}

/// Writes ` = default` when there is one.
fn print_default<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  default: std::option::Option<&crate::domain::ts_module::expr::Expr<V>>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  if let std::option::Option::Some(value) = default {
    writer.spaced(crate::domain::ts_module::token::Token::Assign);
    crate::domain::ts_module::expr_printer::print_expr(writer, value, projection);
  }
}

/// Writes `...rest` when there is one, after a separator when entries precede it.
fn print_rest(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  rest: std::option::Option<&crate::domain::js_literal::name::Name>,
  after_entries: bool,
) {
  if let std::option::Option::Some(name) = rest {
    if after_entries {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    writer.token(crate::domain::ts_module::token::Token::Spread);
    writer.name(name);
  }
}

#[cfg(test)]
mod tests {
  type Pattern = crate::domain::ts_module::pattern::Pattern;

  fn ident(text: &str) -> crate::domain::js_literal::name::Name {
    crate::domain::js_literal::js_ident::JsIdent::new(text)
      .unwrap()
      .into()
  }

  fn name(text: &str) -> Pattern {
    Pattern::Name(ident(text))
  }

  fn property(
    key: &str,
    value: Pattern,
    default: std::option::Option<crate::domain::ts_module::expr::Expr>,
  ) -> crate::domain::ts_module::pattern_property::PatternProperty {
    crate::domain::ts_module::pattern_property::PatternProperty {
      key: crate::domain::ts_module::member_name::MemberName::new(key).unwrap(),
      value,
      default,
    }
  }

  fn element(
    value: Pattern,
    default: std::option::Option<crate::domain::ts_module::expr::Expr>,
  ) -> std::option::Option<crate::domain::ts_module::pattern_element::PatternElement> {
    std::option::Option::Some(crate::domain::ts_module::pattern_element::PatternElement {
      value,
      default,
    })
  }

  fn printed(pattern: &Pattern) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_pattern(
      &mut writer,
      pattern,
      crate::domain::ts_module::projection::Projection::TypeScript,
    );
    writer.finish()
  }

  #[test]
  fn each_pattern_form_prints_its_one_spelling() {
    // Test: empty object and array patterns; a short property, a short property with a default, a rename, a
    // rename with a default, a reserved-word key and a nested array in one object with a rest; an array with a
    // leading hole, an inner hole, a default, a nested object and a rest; a rest alone in each.
    // Justification: one model has one text: a property whose value is its key's name is the short form, and any
    // other is `key: value`; a hole is nothing between two separators; braces hold one space and brackets none,
    // as the literals do.
    let one = || std::option::Option::Some(crate::domain::ts_module::expr::Expr::number(1.0));
    let cases = [
      (
        Pattern::Object {
          properties: std::vec![],
          rest: std::option::Option::None,
        },
        "{}",
      ),
      (
        Pattern::Array {
          elements: std::vec![],
          rest: std::option::Option::None,
        },
        "[]",
      ),
      (
        Pattern::Object {
          properties: std::vec![
            property("a", name("a"), std::option::Option::None),
            property("b", name("b"), one()),
            property("c", name("d"), std::option::Option::None),
            property("e", name("f"), one()),
            property("default", name("chosen"), std::option::Option::None),
            property(
              "list",
              Pattern::Array {
                elements: std::vec![element(name("g"), std::option::Option::None)],
                rest: std::option::Option::None,
              },
              std::option::Option::None,
            ),
          ],
          rest: std::option::Option::Some(ident("others")),
        },
        "{ a, b = 1, c: d, e: f = 1, default: chosen, list: [g], ...others }",
      ),
      (
        Pattern::Array {
          elements: std::vec![
            std::option::Option::None,
            element(name("a"), std::option::Option::None),
            std::option::Option::None,
            element(name("b"), one()),
            element(
              Pattern::Object {
                properties: std::vec![property("c", name("c"), std::option::Option::None)],
                rest: std::option::Option::None,
              },
              std::option::Option::None,
            ),
          ],
          rest: std::option::Option::Some(ident("more")),
        },
        "[, a, , b = 1, { c }, ...more]",
      ),
      (
        Pattern::Object {
          properties: std::vec![],
          rest: std::option::Option::Some(ident("all")),
        },
        "{ ...all }",
      ),
      (
        Pattern::Array {
          elements: std::vec![],
          rest: std::option::Option::Some(ident("all")),
        },
        "[...all]",
      ),
    ];
    for (pattern, expected) in cases {
      std::assert_eq!(printed(&pattern), expected, "{pattern:?}");
    }
  }
}
