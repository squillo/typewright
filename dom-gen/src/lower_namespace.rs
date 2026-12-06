//! `lower_namespace`: `declare namespace N { ... }`, its body modelled like the top level (with no leading block).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The namespace and everything it declares.
pub fn lower_namespace(
  namespace: &oxc::ast::ast::TSNamespaceDeclaration<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::namespace::Namespace, crate::dom_gen_error::DomGenError> {
  let line = source.line(namespace.span);
  let refused = |construct: &'static str| {
    std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line, construct })
  };
  if namespace.kind != oxc::ast::ast::TSNamespaceDeclarationKind::Namespace {
    return refused("a `module` declaration");
  }
  let oxc::ast::ast::TSNamespaceDeclarationBody::TSModuleBlock(block) = &namespace.body else {
    return refused("a dotted namespace");
  };
  if !block.directives.is_empty() {
    return refused("a directive in a namespace");
  }
  std::result::Result::Ok(crate::namespace::Namespace {
    name: std::string::String::from(namespace.id.name.as_str()),
    declarations: crate::lower_statements::lower_statements(&block.body, source, false)?,
    line,
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_namespace_body_is_modelled_and_a_module_a_dotted_name_or_a_directive_is_refused() {
    // Test: `declare namespace CSS { var a: A; function f(): void; }` holds a global and a function; `declare module`,
    // `declare namespace A.B` and a directive inside a body are `Unrepresented` at line 2.
    // Justification: the CSS namespace's factory functions are declarations the model must hold, and the forms it
    // does not model must stop it rather than lose a body.
    match crate::parse_declarations::parse_declarations(
      "declare namespace CSS { var a: A; function f(): void; }",
    ) {
      std::result::Result::Ok(declarations) => {
        let css = &declarations.namespaces["CSS"];
        std::assert_eq!((css.name.as_str(), css.line), ("CSS", 1));
        std::assert!(css.declarations.globals.contains_key("a"));
        std::assert!(css.declarations.functions.contains_key("f"));
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
    for (source, construct) in [
      ("declare module M {}", "a `module` declaration"),
      ("declare namespace A.B {}", "a dotted namespace"),
      (
        "declare namespace N { \"use strict\"; }",
        "a directive in a namespace",
      ),
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(&std::format!("\n{source}\n")),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
          line: 2,
          construct
        }),
        "{source}"
      );
    }
  }
}
