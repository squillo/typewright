//! `lower_variable`: a `declare var` or `declare const`, sorted into a constructor object, a `typeof` alias or a
//! global value.
//!
//! A `var` whose type is an object type literal is a constructor object (`declare var Element: { prototype: Element;
//! new(): Element }`); a `var` whose type is `typeof Y` is an alias of `Y`; anything else, and every `const`, is a
//! global value. The type is lowered first, so a type the model refuses is refused whatever the variable would be.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:41:29Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that a `const` of a `typeof` type is a global, not an alias (kills DG126).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Adds each declarator of `declaration` to `into`; a name already bound to a value is `Duplicate`.
pub fn lower_variable(
  declaration: &oxc::ast::ast::VariableDeclaration<'_>,
  source: &crate::source_text::SourceText<'_>,
  into: &mut crate::declarations::Declarations,
) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
  let binding = match declaration.kind {
    oxc::ast::ast::VariableDeclarationKind::Var => crate::global_binding::GlobalBinding::Var,
    oxc::ast::ast::VariableDeclarationKind::Const => crate::global_binding::GlobalBinding::Const,
    _ => {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
        line: source.line(declaration.span),
        construct: "a `let` or `using` declaration",
      });
    }
  };
  for declarator in declaration.declarations.iter() {
    let line = source.line(declarator.span);
    let refused = |construct: &'static str| {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line, construct })
    };
    let oxc::ast::ast::BindingPattern::BindingIdentifier(identifier) = &declarator.id else {
      return refused("a destructured variable");
    };
    if declarator.init.is_some() {
      return refused("a variable with an initializer");
    }
    let std::option::Option::Some(annotation) = declarator.type_annotation.as_deref() else {
      return refused("a variable with no type");
    };
    let name = std::string::String::from(identifier.name.as_str());
    if into.constructors.contains_key(&name)
      || into.typeof_aliases.contains_key(&name)
      || into.globals.contains_key(&name)
    {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Duplicate {
        line,
        name,
        kind: "a variable",
      });
    }
    match (
      crate::lower_type::lower_type(&annotation.type_annotation, source)?,
      binding,
    ) {
      (crate::lib_type::LibType::Object(members), crate::global_binding::GlobalBinding::Var) => {
        into.constructors.insert(
          name.clone(),
          crate::constructor_object::ConstructorObject {
            name,
            members,
            line,
          },
        );
      }
      (crate::lib_type::LibType::TypeOf(target), crate::global_binding::GlobalBinding::Var) => {
        into.typeof_aliases.insert(
          name.clone(),
          crate::typeof_alias::TypeofAlias { name, target, line },
        );
      }
      (ty, binding) => {
        into.globals.insert(
          name.clone(),
          crate::global_value::GlobalValue {
            name,
            ty,
            binding,
            line,
          },
        );
      }
    }
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  fn parsed(source: &str) -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn each_shape_of_variable_lands_in_its_own_kind() {
    // Test: `var X: {...}` is a constructor object with its members, `var Y: typeof X` an alias of X, `var d: D` a
    // `var` global, `const n: void` a `const` global, and `const C: {...}` a `const` global of an object type, each
    // at its line.
    // Justification: these are the three kinds the plan counts (696 / 5 / 180) plus the one `declare const` the
    // file holds; a variable sorted into the wrong kind is miscounted and later generated as the wrong thing.
    let declarations = parsed(
      "declare var X: { prototype: X; new(): X; };\ndeclare var Y: typeof X;\ndeclare var d: D;\ndeclare const n: void;\ndeclare const C: { a: string; };\n",
    );
    std::assert_eq!(declarations.constructors["X"].members.len(), 2);
    std::assert_eq!(declarations.constructors["X"].line, 1);
    std::assert_eq!(declarations.typeof_aliases["Y"].target, "X");
    std::assert_eq!(
      declarations.globals["d"].binding,
      crate::global_binding::GlobalBinding::Var
    );
    std::assert_eq!(
      declarations.globals["n"],
      crate::global_value::GlobalValue {
        name: std::string::String::from("n"),
        ty: crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Void),
        binding: crate::global_binding::GlobalBinding::Const,
        line: 4,
      }
    );
    std::assert_eq!(
      declarations.globals["C"].binding,
      crate::global_binding::GlobalBinding::Const
    );
    std::assert_eq!(
      (
        declarations.constructors.len(),
        declarations.typeof_aliases.len(),
        declarations.globals.len()
      ),
      (1, 1, 3)
    );
  }

  #[test]
  fn a_second_value_of_one_name_and_each_unmodelled_form_is_refused_at_its_line() {
    // Test: `var a` after `var a`, after a constructor object `a` and after an alias `a` is `Duplicate` at line 2;
    // `let`, an initializer, a pattern and a missing type are each `Unrepresented` at their line.
    // Justification: a model holds one value per name; a silent overwrite would lose a declaration.
    for first in [
      "declare var a: A;",
      "declare var a: { x: A; };",
      "declare var a: typeof b;",
    ] {
      std::assert_eq!(
        crate::parse_declarations::parse_declarations(&std::format!(
          "{first}\ndeclare var a: B;\n"
        )),
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Duplicate {
          line: 2,
          name: std::string::String::from("a"),
          kind: "a variable",
        }),
        "{first}"
      );
    }
    for (source, construct) in [
      ("declare let a: A;", "a `let` or `using` declaration"),
      ("declare const a = 1;", "a variable with an initializer"),
      ("declare var { a }: A;", "a destructured variable"),
      ("declare var a;", "a variable with no type"),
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

  #[test]
  fn a_const_of_a_typeof_type_is_a_global_not_an_alias() {
    // Test: `declare const Z: typeof X;` is a `const` global whose type is `typeof X`, and no alias.
    // Justification: only a `var` names a constructor's alias (the 5 the plan counts); a `const` of the same type is a
    // value, and sorting it as an alias would miscount both kinds and generate a constructor that is not one.
    let declarations = parsed("declare var X: { new(): X; };\ndeclare const Z: typeof X;\n");
    std::assert!(declarations.typeof_aliases.is_empty());
    std::assert_eq!(
      declarations.globals["Z"],
      crate::global_value::GlobalValue {
        name: std::string::String::from("Z"),
        ty: crate::lib_type::LibType::TypeOf(std::string::String::from("X")),
        binding: crate::global_binding::GlobalBinding::Const,
        line: 2,
      }
    );
  }
}
