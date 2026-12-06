//! `lower_member_key`: a member's key: an identifier, a string literal, or a well-known symbol.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The key; `computed` is whether it is written in brackets.
///
/// oxc gives an identifier key only unbracketed (a bracketed `[x]` is an expression) and a member-expression key
/// only bracketed, so only a string key needs `computed`: `"a"` is a key and `["a"]` is refused.
pub fn lower_member_key(
  key: &oxc::ast::ast::PropertyKey<'_>,
  computed: bool,
  line: u32,
) -> std::result::Result<crate::member_key::MemberKey, crate::dom_gen_error::DomGenError> {
  let refused = |construct: &'static str| {
    std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line, construct })
  };
  match key {
    oxc::ast::ast::PropertyKey::StaticIdentifier(identifier) => std::result::Result::Ok(
      crate::member_key::MemberKey::Name(std::string::String::from(identifier.name.as_str())),
    ),
    oxc::ast::ast::PropertyKey::StringLiteral(text) if !computed => match text.value.as_str() {
      std::option::Option::Some(text) => std::result::Result::Ok(
        crate::member_key::MemberKey::Text(std::string::String::from(text)),
      ),
      std::option::Option::None => refused("a member key holding a lone surrogate"),
    },
    oxc::ast::ast::PropertyKey::StaticMemberExpression(member)
      if std::matches!(
        &member.object,
        oxc::ast::ast::Expression::Identifier(object) if object.name.as_str() == "Symbol"
      ) =>
    {
      std::result::Result::Ok(crate::member_key::MemberKey::Symbol(
        std::string::String::from(member.property.name.as_str()),
      ))
    }
    _ => refused("a member key that is not an identifier, a string or `[Symbol.name]`"),
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_identifier_a_string_and_a_well_known_symbol_are_keys_and_nothing_else_is() {
    // Test: `a`, `"click"` and `[Symbol.iterator]` key three members by name, text and symbol; a computed name, a
    // number, a computed string, a non-`Symbol` member expression and a string holding a lone surrogate are each
    // `Unrepresented` at line 2.
    // Justification: the event maps key by string and the iterables by symbol; a key read as another form would put
    // a member under a name it does not have.
    match crate::parse_declarations::parse_declarations(
      "interface A { a: X; \"click\": Y; [Symbol.iterator](): Z; }",
    ) {
      std::result::Result::Ok(declarations) => std::assert_eq!(
        declarations.interfaces["A"]
          .members
          .iter()
          .map(|member| member.key.clone())
          .collect::<std::vec::Vec<_>>(),
        [
          crate::member_key::MemberKey::Name(std::string::String::from("a")),
          crate::member_key::MemberKey::Text(std::string::String::from("click")),
          crate::member_key::MemberKey::Symbol(std::string::String::from("iterator")),
        ]
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    let other = "a member key that is not an identifier, a string or `[Symbol.name]`";
    for (source, construct) in [
      ("interface A {\n[x]: B;\n}", other),
      ("interface A {\n1: B;\n}", other),
      ("interface A {\n[\"x\"]: B;\n}", other),
      ("interface A {\n[Other.x]: B;\n}", other),
      (
        "interface A {\n\"\\uD800\": B;\n}",
        "a member key holding a lone surrogate",
      ),
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(source),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line: 2,
          construct
        }),
        "{source}"
      );
    }
  }
}
