//! `lower_member`: one member signature of an interface or object type, with its kind.
//!
//! oxc's declaration-file grammar already refuses a getter with parameters, a setter with a return type or other than
//! one parameter, and a `static` index signature, so none of them reaches here as a tree.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The member `signature` declares.
pub fn lower_member(
  signature: &oxc::ast::ast::TSSignature<'_>,
  source: &crate::source_text::SourceText<'_>,
) -> std::result::Result<crate::member::Member, crate::dom_gen_error::DomGenError> {
  let line = source.line(oxc::span::GetSpan::span(signature));
  let refused = |construct: &'static str| {
    std::result::Result::Err(crate::dom_gen_error::DomGenError::Unrepresented { line, construct })
  };
  let (key, kind) = match signature {
    oxc::ast::ast::TSSignature::TSPropertySignature(property) => {
      let ty = crate::lower_annotation::lower_annotation(
        property.type_annotation.as_deref(),
        line,
        "a property with no type",
        source,
      )?;
      let kind = match ty {
        crate::lib_type::LibType::Literal(value @ crate::literal::Literal::Number(_))
          if property.readonly && !property.optional =>
        {
          crate::member_kind::MemberKind::Constant { value }
        }
        ty if property.readonly => crate::member_kind::MemberKind::ReadonlyProperty {
          ty,
          optional: property.optional,
        },
        ty => crate::member_kind::MemberKind::WritableProperty {
          ty,
          optional: property.optional,
        },
      };
      (
        crate::lower_member_key::lower_member_key(&property.key, property.computed, line)?,
        kind,
      )
    }
    oxc::ast::ast::TSSignature::TSMethodSignature(method) => {
      let key = crate::lower_member_key::lower_member_key(&method.key, method.computed, line)?;
      let kind = match method.kind {
        oxc::ast::ast::TSMethodSignatureKind::Method => crate::member_kind::MemberKind::Method {
          signature: crate::lower_signature::lower_signature(
            method.type_parameters.as_deref(),
            method.this_param.as_deref(),
            &method.params,
            method.return_type.as_deref(),
            line,
            source,
          )?,
          optional: method.optional,
        },
        oxc::ast::ast::TSMethodSignatureKind::Get => crate::member_kind::MemberKind::Getter {
          ty: crate::lower_annotation::lower_annotation(
            method.return_type.as_deref(),
            line,
            "a getter with no type",
            source,
          )?,
        },
        oxc::ast::ast::TSMethodSignatureKind::Set => {
          let mut parameters = crate::lower_parameters::lower_parameters(&method.params, source)?;
          match (parameters.pop(), parameters.is_empty()) {
            (std::option::Option::Some(parameter), true) => {
              crate::member_kind::MemberKind::Setter { parameter }
            }
            _ => return refused("a setter without exactly one parameter"),
          }
        }
      };
      (key, kind)
    }
    oxc::ast::ast::TSSignature::TSCallSignatureDeclaration(call) => (
      crate::member_key::MemberKey::Unnamed,
      crate::member_kind::MemberKind::Call {
        signature: crate::lower_signature::lower_signature(
          call.type_parameters.as_deref(),
          call.this_param.as_deref(),
          &call.params,
          call.return_type.as_deref(),
          line,
          source,
        )?,
      },
    ),
    oxc::ast::ast::TSSignature::TSConstructSignatureDeclaration(construct) => (
      crate::member_key::MemberKey::Unnamed,
      crate::member_kind::MemberKind::Constructor {
        signature: crate::lower_signature::lower_signature(
          construct.type_parameters.as_deref(),
          std::option::Option::None,
          &construct.params,
          construct.return_type.as_deref(),
          line,
          source,
        )?,
      },
    ),
    oxc::ast::ast::TSSignature::TSIndexSignature(index) => (
      crate::member_key::MemberKey::Unnamed,
      crate::member_kind::MemberKind::Index {
        key: crate::parameter::Parameter {
          name: std::string::String::from(index.parameter.name.as_str()),
          ty: crate::lower_type::lower_type(
            &index.parameter.type_annotation.type_annotation,
            source,
          )?,
          optional: false,
          rest: false,
        },
        value: crate::lower_type::lower_type(&index.type_annotation.type_annotation, source)?,
        readonly: index.readonly,
      },
    ),
  };
  std::result::Result::Ok(crate::member::Member { key, kind, line })
}

#[cfg(test)]
mod tests {
  fn members(source: &str) -> std::vec::Vec<crate::member::Member> {
    match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(declarations) => declarations.interfaces["A"].members.clone(),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  fn named(name: &str) -> crate::lib_type::LibType {
    crate::lib_type::LibType::Reference {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    }
  }

  fn one(name: &str, ty: crate::lib_type::LibType) -> crate::parameter::Parameter {
    crate::parameter::Parameter {
      name: std::string::String::from(name),
      ty,
      optional: false,
      rest: false,
    }
  }

  #[test]
  fn each_member_form_has_its_own_kind() {
    // Test: one interface holds a readonly, a writable and an optional property; a constant (`readonly X: 1`); a
    // readonly optional numeric literal and a readonly string literal (both properties, not constants); a writable
    // numeric literal; a getter and a setter; a method and an optional method; a call, a construct and a readonly
    // index signature: each lowers to its own kind with its type, on its own line.
    // Justification: the agreement check reads a member's kind to know whether it may be read, written or called; a
    // getter read as a method, or a constant read as a property, would check the wrong fact.
    let kinds: std::vec::Vec<crate::member_kind::MemberKind> = members(
      "interface A {\nreadonly r: R;\nw: W;\no?: O;\nreadonly C: 1;\nreadonly p?: 2;\nreadonly k: \"file\";\nn: 3;\nget g(): G;\nset s(v: S);\nm(a: P): M;\nq?(): Q;\n(c: P): C;\nnew (c: P): A;\nreadonly [i: number]: I;\n}\n",
    )
    .into_iter()
    .enumerate()
    .map(|(index, member)| {
      std::assert_eq!(member.line as usize, index + 2);
      member.kind
    })
    .collect();
    let signature = |parameters: std::vec::Vec<crate::parameter::Parameter>, returns: &str| {
      crate::signature::Signature {
        type_parameters: std::vec::Vec::new(),
        this: std::option::Option::None,
        parameters,
        returns: named(returns),
      }
    };
    let number = |text: &str| {
      crate::lib_type::LibType::Literal(crate::literal::Literal::Number(std::string::String::from(
        text,
      )))
    };
    std::assert_eq!(
      kinds,
      [
        crate::member_kind::MemberKind::ReadonlyProperty {
          ty: named("R"),
          optional: false
        },
        crate::member_kind::MemberKind::WritableProperty {
          ty: named("W"),
          optional: false
        },
        crate::member_kind::MemberKind::WritableProperty {
          ty: named("O"),
          optional: true
        },
        crate::member_kind::MemberKind::Constant {
          value: crate::literal::Literal::Number(std::string::String::from("1"))
        },
        crate::member_kind::MemberKind::ReadonlyProperty {
          ty: number("2"),
          optional: true
        },
        crate::member_kind::MemberKind::ReadonlyProperty {
          ty: crate::lib_type::LibType::Literal(crate::literal::Literal::String(
            std::string::String::from("file")
          )),
          optional: false,
        },
        crate::member_kind::MemberKind::WritableProperty {
          ty: number("3"),
          optional: false
        },
        crate::member_kind::MemberKind::Getter { ty: named("G") },
        crate::member_kind::MemberKind::Setter {
          parameter: one("v", named("S"))
        },
        crate::member_kind::MemberKind::Method {
          signature: signature(std::vec![one("a", named("P"))], "M"),
          optional: false
        },
        crate::member_kind::MemberKind::Method {
          signature: signature(std::vec::Vec::new(), "Q"),
          optional: true
        },
        crate::member_kind::MemberKind::Call {
          signature: signature(std::vec![one("c", named("P"))], "C")
        },
        crate::member_kind::MemberKind::Constructor {
          signature: signature(std::vec![one("c", named("P"))], "A")
        },
        crate::member_kind::MemberKind::Index {
          key: one(
            "i",
            crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number)
          ),
          value: named("I"),
          readonly: true,
        },
      ]
    );
  }

  #[test]
  fn a_member_with_no_type_is_refused_at_its_line() {
    // Test: a property and a getter with no type are each `Unrepresented` at line 2, naming what is missing.
    // Justification: a member with no written type is `any` to TypeScript; modelling it as anything would be a guess.
    for (source, construct) in [
      ("interface A {\nx;\n}", "a property with no type"),
      ("interface A {\nget x();\n}", "a getter with no type"),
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
