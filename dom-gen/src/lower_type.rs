//! `lower_type`: an oxc type node as a `LibType`.
//!
//! Every construct the two vendored files use has a variant; any other is `Unrepresented`, naming its line and what
//! it is, so a file that starts using one (a mapped or conditional type, a template literal type) stops the model
//! instead of losing a type.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's rulings "Check in place (Recommended)" and "Re-pin, pin names (Recommended)"): the `this` type lowers to `LibType::This`, no longer refused; a test pins it, appended last.

fn keyword(
  keyword: crate::keyword::Keyword,
) -> std::result::Result<crate::lib_type::LibType, crate::dom_gen_error::DomGenError> {
  std::result::Result::Ok(crate::lib_type::LibType::Keyword(keyword))
}

fn boxed(
  ty: &oxc::ast::ast::TSType<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<std::boxed::Box<crate::lib_type::LibType>, crate::dom_gen_error::DomGenError>
{
  lower_type(ty, source).map(std::boxed::Box::new)
}

fn each(
  types: &[oxc::ast::ast::TSType<'_>],
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<std::vec::Vec<crate::lib_type::LibType>, crate::dom_gen_error::DomGenError>
{
  types.iter().map(|ty| lower_type(ty, source)).collect()
}

/// The type `ty` is, structured.
pub fn lower_type(
  ty: &oxc::ast::ast::TSType<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::lib_type::LibType, crate::dom_gen_error::DomGenError> {
  let refused = |construct: &'static str| {
    std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
      line: source.line(oxc::span::GetSpan::span(ty)),
      construct,
    })
  };
  match ty {
    oxc::ast::ast::TSType::TSAnyKeyword(_) => keyword(crate::keyword::Keyword::Any),
    oxc::ast::ast::TSType::TSUnknownKeyword(_) => keyword(crate::keyword::Keyword::Unknown),
    oxc::ast::ast::TSType::TSNeverKeyword(_) => keyword(crate::keyword::Keyword::Never),
    oxc::ast::ast::TSType::TSVoidKeyword(_) => keyword(crate::keyword::Keyword::Void),
    oxc::ast::ast::TSType::TSUndefinedKeyword(_) => keyword(crate::keyword::Keyword::Undefined),
    oxc::ast::ast::TSType::TSNullKeyword(_) => keyword(crate::keyword::Keyword::Null),
    oxc::ast::ast::TSType::TSStringKeyword(_) => keyword(crate::keyword::Keyword::String),
    oxc::ast::ast::TSType::TSNumberKeyword(_) => keyword(crate::keyword::Keyword::Number),
    oxc::ast::ast::TSType::TSBooleanKeyword(_) => keyword(crate::keyword::Keyword::Boolean),
    oxc::ast::ast::TSType::TSBigIntKeyword(_) => keyword(crate::keyword::Keyword::BigInt),
    oxc::ast::ast::TSType::TSLiteralType(literal) => {
      crate::lower_literal::lower_literal(&literal.literal, source)
        .map(crate::lib_type::LibType::Literal)
    }
    oxc::ast::ast::TSType::TSTypeReference(reference) => {
      std::result::Result::Ok(crate::lib_type::LibType::Reference {
        name: crate::lower_type_name::lower_type_name(&reference.type_name, source)?,
        arguments: match reference.type_arguments.as_deref() {
          std::option::Option::Some(arguments) => each(&arguments.params, source)?,
          std::option::Option::None => std::vec::Vec::new(),
        },
      })
    }
    oxc::ast::ast::TSType::TSArrayType(array) => {
      boxed(&array.element_type, source).map(crate::lib_type::LibType::Array)
    }
    oxc::ast::ast::TSType::TSTupleType(tuple) => tuple
      .element_types
      .iter()
      .map(|element| match element.as_ts_type() {
        std::option::Option::Some(ty) => lower_type(ty, source),
        std::option::Option::None => {
          std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented {
            line: source.line(oxc::span::GetSpan::span(element)),
            construct: "an optional or rest tuple element",
          })
        }
      })
      .collect::<std::result::Result<std::vec::Vec<_>, _>>()
      .map(crate::lib_type::LibType::Tuple),
    oxc::ast::ast::TSType::TSUnionType(union) => {
      each(&union.types, source).map(crate::lib_type::LibType::Union)
    }
    oxc::ast::ast::TSType::TSIntersectionType(intersection) => {
      each(&intersection.types, source).map(crate::lib_type::LibType::Intersection)
    }
    oxc::ast::ast::TSType::TSParenthesizedType(inner) => lower_type(&inner.type_annotation, source),
    oxc::ast::ast::TSType::TSFunctionType(function) => crate::lower_signature::lower_signature(
      function.type_parameters.as_deref(),
      function.this_param.as_deref(),
      &function.params,
      std::option::Option::Some(&function.return_type),
      source.line(function.span),
      source,
    )
    .map(|signature| crate::lib_type::LibType::Function(std::boxed::Box::new(signature))),
    oxc::ast::ast::TSType::TSTypeLiteral(object) => object
      .members
      .iter()
      .map(|member| crate::lower_member::lower_member(member, source))
      .collect::<std::result::Result<std::vec::Vec<_>, _>>()
      .map(crate::lib_type::LibType::Object),
    oxc::ast::ast::TSType::TSTypeOperatorType(operator) => match operator.operator {
      oxc::ast::ast::TSTypeOperatorOperator::Keyof => {
        boxed(&operator.type_annotation, source).map(crate::lib_type::LibType::Keyof)
      }
      oxc::ast::ast::TSTypeOperatorOperator::Readonly => refused("a `readonly` type operator"),
      oxc::ast::ast::TSTypeOperatorOperator::Unique => refused("a `unique symbol` type"),
    },
    oxc::ast::ast::TSType::TSIndexedAccessType(indexed) => {
      std::result::Result::Ok(crate::lib_type::LibType::Indexed {
        object: boxed(&indexed.object_type, source)?,
        index: boxed(&indexed.index_type, source)?,
      })
    }
    oxc::ast::ast::TSType::TSTypeQuery(query) if query.type_arguments.is_none() => {
      match query.expr_name.as_ts_type_name() {
        std::option::Option::Some(name) => crate::lower_type_name::lower_type_name(name, source)
          .map(crate::lib_type::LibType::TypeOf),
        std::option::Option::None => refused("a `typeof import(...)` type"),
      }
    }
    oxc::ast::ast::TSType::TSThisType(_) => std::result::Result::Ok(crate::lib_type::LibType::This),
    oxc::ast::ast::TSType::TSConstructorType(_) => refused("a constructor type"),
    oxc::ast::ast::TSType::TSTypeQuery(_) => refused("a `typeof` type with type arguments"),
    oxc::ast::ast::TSType::TSConditionalType(conditional) => {
      std::result::Result::Ok(crate::lib_type::LibType::Conditional {
        check: boxed(&conditional.check_type, source)?,
        extends: boxed(&conditional.extends_type, source)?,
        then: boxed(&conditional.true_type, source)?,
        otherwise: boxed(&conditional.false_type, source)?,
      })
    }
    oxc::ast::ast::TSType::TSMappedType(_) => refused("a mapped type"),
    oxc::ast::ast::TSType::TSTemplateLiteralType(template) => {
      std::result::Result::Ok(crate::lib_type::LibType::Template {
        texts: template
          .quasis
          .iter()
          .map(|quasi| std::string::String::from(quasi.value.raw.as_str()))
          .collect(),
        types: each(&template.types, source)?,
      })
    }
    oxc::ast::ast::TSType::TSInferType(_) => refused("an `infer` type"),
    oxc::ast::ast::TSType::TSImportType(_) => refused("an `import(...)` type"),
    oxc::ast::ast::TSType::TSTypePredicate(predicate) => match (
      &predicate.parameter_name,
      predicate.asserts,
      predicate.type_annotation.as_deref(),
    ) {
      (
        oxc::ast::ast::TSTypePredicateName::This(_),
        false,
        std::option::Option::Some(annotation),
      ) => boxed(&annotation.type_annotation, source).map(crate::lib_type::LibType::ThisIs),
      _ => refused("a type predicate other than `this is T`"),
    },
    oxc::ast::ast::TSType::TSNamedTupleMember(_) => refused("a named tuple member"),
    oxc::ast::ast::TSType::TSSymbolKeyword(_) => refused("the `symbol` type"),
    oxc::ast::ast::TSType::TSObjectKeyword(_) => refused("the `object` type"),
    oxc::ast::ast::TSType::TSIntrinsicKeyword(_) => refused("the `intrinsic` keyword"),
    oxc::ast::ast::TSType::JSDocNullableType(_)
    | oxc::ast::ast::TSType::JSDocNonNullableType(_)
    | oxc::ast::ast::TSType::JSDocUnknownType(_) => refused("a JSDoc type"),
  }
}

#[cfg(test)]
mod tests {
  fn alias(source: &str, name: &str) -> crate::lib_type::LibType {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => match declarations.type_aliases.get(name) {
        std::option::Option::Some(alias) => alias.ty.clone(),
        std::option::Option::None => std::panic!("{name} is not declared"),
      },
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn named(name: &str) -> crate::lib_type::LibType {
    crate::lib_type::LibType::Reference {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    }
  }

  fn keyword(keyword: crate::keyword::Keyword) -> crate::lib_type::LibType {
    crate::lib_type::LibType::Keyword(keyword)
  }

  #[test]
  fn every_keyword_and_literal_lowers_to_its_own_value() {
    // Test: a union of the ten keywords the files use lowers to those keywords in order, and a union of a string, a
    // number, a negative number written in hex and a boolean keeps each literal (the numbers as written).
    // Justification: a keyword arm that lowered to another keyword would make `string | null` read as something else
    // to every check.
    std::assert_eq!(
      alias(
        "type K = any | unknown | never | void | undefined | null | string | number | boolean | bigint;",
        "K"
      ),
      crate::lib_type::LibType::Union(std::vec![
        keyword(crate::keyword::Keyword::Any),
        keyword(crate::keyword::Keyword::Unknown),
        keyword(crate::keyword::Keyword::Never),
        keyword(crate::keyword::Keyword::Void),
        keyword(crate::keyword::Keyword::Undefined),
        keyword(crate::keyword::Keyword::Null),
        keyword(crate::keyword::Keyword::String),
        keyword(crate::keyword::Keyword::Number),
        keyword(crate::keyword::Keyword::Boolean),
        keyword(crate::keyword::Keyword::BigInt),
      ])
    );
    std::assert_eq!(
      alias("type L = \"a\" | 1 | -0x2 | true | false;", "L"),
      crate::lib_type::LibType::Union(std::vec![
        crate::lib_type::LibType::Literal(crate::literal::Literal::String(
          std::string::String::from("a")
        )),
        crate::lib_type::LibType::Literal(crate::literal::Literal::Number(
          std::string::String::from("1")
        )),
        crate::lib_type::LibType::Literal(crate::literal::Literal::Number(
          std::string::String::from("-0x2")
        )),
        crate::lib_type::LibType::Literal(crate::literal::Literal::Boolean(true)),
        crate::lib_type::LibType::Literal(crate::literal::Literal::Boolean(false)),
      ])
    );
  }

  #[test]
  fn every_compound_type_the_files_use_keeps_its_structure() {
    // Test: a qualified generic reference with an array argument, a tuple, an intersection, a parenthesized type, a
    // function type with `this`, optional and rest parameters, an object type, `keyof`, an indexed access, `typeof`,
    // a template literal type, a conditional type and `this is T` each lower to their variant with their parts.
    // Justification: each is a construct lib.dom.d.ts or lib.webworker.d.ts uses; a part dropped or swapped (the
    // two sides of an indexed access, the branches of a conditional) is a different type.
    std::assert_eq!(
      alias("type R = A.B<C, D[]>;", "R"),
      crate::lib_type::LibType::Reference {
        name: std::string::String::from("A.B"),
        arguments: std::vec![
          named("C"),
          crate::lib_type::LibType::Array(std::boxed::Box::new(named("D")))
        ],
      }
    );
    std::assert_eq!(
      alias("type U = [A, B];", "U"),
      crate::lib_type::LibType::Tuple(std::vec![named("A"), named("B")])
    );
    std::assert_eq!(
      alias("type I = (A & B);", "I"),
      crate::lib_type::LibType::Intersection(std::vec![named("A"), named("B")])
    );
    std::assert_eq!(
      alias("type F = (this: W, a: A, b?: B, ...c: C[]) => R;", "F"),
      crate::lib_type::LibType::Function(std::boxed::Box::new(crate::signature::Signature {
        type_parameters: std::vec::Vec::new(),
        this: std::option::Option::Some(named("W")),
        parameters: std::vec![
          crate::parameter::Parameter {
            name: std::string::String::from("a"),
            ty: named("A"),
            optional: false,
            rest: false
          },
          crate::parameter::Parameter {
            name: std::string::String::from("b"),
            ty: named("B"),
            optional: true,
            rest: false
          },
          crate::parameter::Parameter {
            name: std::string::String::from("c"),
            ty: crate::lib_type::LibType::Array(std::boxed::Box::new(named("C"))),
            optional: false,
            rest: true,
          },
        ],
        returns: named("R"),
      }))
    );
    std::assert_eq!(
      alias("type O = { a: A; };", "O"),
      crate::lib_type::LibType::Object(std::vec![crate::member::Member {
        key: crate::member_key::MemberKey::Name(std::string::String::from("a")),
        kind: crate::member_kind::MemberKind::WritableProperty {
          ty: named("A"),
          optional: false
        },
        line: 1,
      }])
    );
    std::assert_eq!(
      alias("type Ko = keyof M;", "Ko"),
      crate::lib_type::LibType::Keyof(std::boxed::Box::new(named("M")))
    );
    std::assert_eq!(
      alias("type X = M[K];", "X"),
      crate::lib_type::LibType::Indexed {
        object: std::boxed::Box::new(named("M")),
        index: std::boxed::Box::new(named("K")),
      }
    );
    std::assert_eq!(
      alias("type Q = typeof globalThis.x;", "Q"),
      crate::lib_type::LibType::TypeOf(std::string::String::from("globalThis.x"))
    );
    std::assert_eq!(
      alias("type Te = `a${string}b${number}`;", "Te"),
      crate::lib_type::LibType::Template {
        texts: std::vec![
          std::string::String::from("a"),
          std::string::String::from("b"),
          std::string::String::new(),
        ],
        types: std::vec![
          keyword(crate::keyword::Keyword::String),
          keyword(crate::keyword::Keyword::Number),
        ],
      }
    );
    std::assert_eq!(
      alias("type Co = T extends U ? X : Y;", "Co"),
      crate::lib_type::LibType::Conditional {
        check: std::boxed::Box::new(named("T")),
        extends: std::boxed::Box::new(named("U")),
        then: std::boxed::Box::new(named("X")),
        otherwise: std::boxed::Box::new(named("Y")),
      }
    );
    match crate::parse_declarations::parse_declarations("interface E { m(): this is H; }") {
      std::result::Result::Ok(declarations) => std::assert!(std::matches!(
        &declarations.interfaces["E"].members[0].kind,
        crate::member_kind::MemberKind::Method { signature, .. }
          if signature.returns == crate::lib_type::LibType::ThisIs(std::boxed::Box::new(named("H")))
      )),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn each_construct_the_files_do_not_use_is_refused_by_name_at_its_line() {
    // Test: on line 2 of a fixture, `symbol`, `object`, a constructor type, `readonly T[]`, `unique symbol`, a
    // mapped type, `infer`, an `import(...)` type, a named or an optional tuple member, `typeof` with type arguments
    // or of an import, a parameter predicate, an `asserts` predicate with and without a type, a bigint literal,
    // `intrinsic` and a JSDoc type are each `Unrepresented`, at line 2, naming the construct.
    // Justification: the rule is "a construct the model does not represent is a typed error that names its line,
    // never a skip"; each arm is one such construct, and a skip would let a type vanish from the model unseen.
    for (source, construct) in [
      ("type A = symbol;", "the `symbol` type"),
      ("type A = object;", "the `object` type"),
      ("type A = new () => B;", "a constructor type"),
      ("type A = readonly B[];", "a `readonly` type operator"),
      ("declare var a: unique symbol;", "a `unique symbol` type"),
      ("type A = { [K in B]: C };", "a mapped type"),
      ("type A = B extends C<infer D> ? D : E;", "an `infer` type"),
      ("type A = import(\"x\").B;", "an `import(...)` type"),
      ("type A = [a: B];", "a named tuple member"),
      ("type A = [B?];", "an optional or rest tuple element"),
      (
        "type A = typeof b<C>;",
        "a `typeof` type with type arguments",
      ),
      (
        "type A = typeof import(\"x\");",
        "a `typeof import(...)` type",
      ),
      (
        "declare function f(x: unknown): x is B;",
        "a type predicate other than `this is T`",
      ),
      (
        "interface A { m(): asserts this is B; }",
        "a type predicate other than `this is T`",
      ),
      (
        "interface A { m(): asserts this; }",
        "a type predicate other than `this is T`",
      ),
      ("type A = 1n;", "a bigint literal type"),
      ("type A = intrinsic;", "the `intrinsic` keyword"),
      ("type A = ?B;", "a JSDoc type"),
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
  fn a_this_return_lowers_to_the_type_of_the_receiver() {
    // Test: `m(): this` on an interface lowers to a method whose return is `LibType::This`.
    // Justification: the ES lib returns `this` from `Map.set`, `Set.add` and their kin, so a hand member that gives the
    // receiver back is checked against it; a `this` read as anything else would match some other type.
    match crate::parse_declarations::parse_declarations("interface A { m(): this; }") {
      std::result::Result::Ok(declarations) => std::assert!(std::matches!(
        &declarations.interfaces["A"].members[0].kind,
        crate::member_kind::MemberKind::Method { signature, .. }
          if signature.returns == crate::lib_type::LibType::This
      )),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
