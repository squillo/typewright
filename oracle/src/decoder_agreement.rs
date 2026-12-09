//! Verify field reads and helper types against each local interface.
//!
//! Revision History
//! - 2026-12-03T23:20:37Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Verify field reads and helper types against each local interface.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:32:22Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): a decoder may return a type the module imports with `import type` (ts-rs's bindings); only its name is checked, since its shape is declared elsewhere.

/// Compare every local record decoder's output keys, own reads and called helper return types
/// with its interface. Annotation-only interfaces have no decoder. A decoder may also return a type the module
/// imports with `import type` (`imported`): its shape is declared elsewhere (ts-rs's bindings), so only its name is
/// checked here.
pub(crate) fn check(
  statements: &[oxc::ast::ast::Statement<'_>],
  imported: &[&str],
) -> Result<(), crate::oracle_error::OracleError> {
  type S<'a> = oxc::ast::ast::Statement<'a>;
  type E<'a> = oxc::ast::ast::Expression<'a>;
  let mut decoders = std::collections::BTreeMap::new();
  for statement in statements {
    if let S::VariableDeclaration(declaration) = statement {
      for binding in &declaration.declarations {
        if let Some(name) = binding.id.get_identifier_name()
          && let Some(key) = name.as_str().strip_prefix("typewright$decode$")
        {
          let Some(E::ArrowFunctionExpression(arrow)) = &binding.init else {
            return Err(crate::oracle_error::OracleError::Decoder {
              name: key.into(),
              reason: "expected a decoder arrow".into(),
            });
          };
          decoders.insert(key, arrow);
        }
      }
    }
  }
  for (name, arrow) in &decoders {
    if arrow.params.items.len() == 1 {
      let declared = imported.contains(name)
        || statements.iter().any(|statement| match statement {
          S::TSInterfaceDeclaration(interface) => interface.id.name == *name,
          S::TSTypeAliasDeclaration(alias) => alias.id.name == *name,
          _ => false,
        });
      let returns = arrow
        .return_type
        .as_ref()
        .map(|annotation| &annotation.type_annotation);
      if !declared
        || !matches!(returns, Some(oxc::ast::ast::TSType::TSTypeReference(reference))
        if matches!(&reference.type_name, oxc::ast::ast::TSTypeName::IdentifierReference(id) if id.name == *name))
      {
        return Err(crate::oracle_error::OracleError::Decoder {
          name: (*name).into(),
          reason: "decoder must return its named declaration".into(),
        });
      }
    }
  }
  for statement in statements {
    let S::TSInterfaceDeclaration(interface) = statement else {
      continue;
    };
    let name = interface.id.name.as_str();
    let Some(arrow) = decoders.get(name) else {
      continue;
    };
    let refused = |reason: &str| crate::oracle_error::OracleError::Decoder {
      name: name.into(),
      reason: reason.into(),
    };
    let Some(E::ConditionalExpression(guard)) = arrow.body.as_expression() else {
      return Err(refused("missing record guard"));
    };
    let E::ObjectExpression(object) = &guard.consequent else {
      return Err(refused("missing record result"));
    };
    if interface.body.body.len() != object.properties.len() {
      return Err(refused("field counts differ"));
    }
    for (member, entry) in interface.body.body.iter().zip(&object.properties) {
      let oxc::ast::ast::TSSignature::TSPropertySignature(field) = member else {
        return Err(refused("expected an interface field"));
      };
      let oxc::ast::ast::PropertyKey::StaticIdentifier(key) = &field.key else {
        return Err(refused("expected a field name"));
      };
      let key = key.name.as_str();
      let oxc::ast::ast::ObjectPropertyKind::ObjectProperty(property) = entry else {
        return Err(refused(key));
      };
      let E::CallExpression(call) = &property.value else {
        return Err(refused(key));
      };
      let E::Identifier(helper) = &call.callee else {
        return Err(refused(key));
      };
      let returns = helper
        .name
        .as_str()
        .strip_prefix("typewright$decode$")
        .and_then(|helper| decoders.get(helper))
        .and_then(|arrow| arrow.return_type.as_ref());
      let Some((returns, annotation)) = returns.zip(field.type_annotation.as_ref()) else {
        return Err(refused(key));
      };
      let read = call
        .arguments
        .first()
        .and_then(oxc::ast::ast::Argument::as_expression);
      let expected = format!(
        "Object.prototype.hasOwnProperty.call(value, '{key}') && '{key}' in value ? value.{key} : undefined"
      );
      let allocator = oxc::allocator::Allocator::default();
      let expected = oxc::parser::Parser::new(&allocator, &expected, oxc::span::SourceType::ts())
        .parse_expression()
        .map_err(|_| refused(key))?;
      let same_key = match (&property.key, property.computed) {
        (oxc::ast::ast::PropertyKey::StaticIdentifier(id), false) => {
          key != "__proto__" && id.name == key
        }
        (oxc::ast::ast::PropertyKey::StringLiteral(text), true) => {
          key == "__proto__" && text.value.as_str() == Some(key)
        }
        _ => false,
      };
      if !same_key
        || !oxc::span::ContentEq::content_eq(&returns.type_annotation, &annotation.type_annotation)
        || !read.is_some_and(|read| oxc::span::ContentEq::content_eq(read, &expected))
      {
        return Err(refused(key));
      }
    }
  }
  Ok(())
}
