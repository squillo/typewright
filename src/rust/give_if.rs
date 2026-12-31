//! `Block::give_if`: `if (test) { return value; }`, a value body's early return (the owner's ruling "Value guards
//! (Recommended)").
//!
//! A value arrow or function ends in the value it gives. One that can give its value before the end, a find-first that
//! has met its match or a guard with a fallback, gives it here. The value is given where the body's `R` is wanted
//! (`Given`), so the early return is typed as the body's tail is, and TypeScript sees one return type. A walk's body
//! is no function body: its block's type is `InWalk`, no `ValueTy`, so it offers no `give_if` and no value is given from
//! inside a loop. Find-first is a bounded recursion (the Typed Layer, "Bounded recursion and slices"). A void block
//! leaves with `bail` and the guards that return nothing.
//!
//! Revision History
//! - 2026-12-30T16:56:10Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): NEW.

impl<'s, R: crate::rust::value_ty::ValueTy, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, '_, R, At>
{
  /// `if (test) { return value; }`: the body gives `value` when `test` holds, and goes on otherwise. `value` is given
  /// where an `R` is wanted: an `R`, or a bare `null` where `R` is `P | null`.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `test` or `value` reads a declaration whose block has closed; `AfterThrow` or `AfterTryGive`
  /// once the block has ended.
  pub fn give_if(
    &mut self,
    test: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    value: &dyn crate::rust::given::Given<'s, R>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test: test.expr().clone(),
        consequent: std::vec![crate::domain::ts_module::stmt::Stmt::Return(
          std::option::Option::Some(value.expr().clone())
        )],
        alternate: std::option::Option::None,
      },
      &[test.refs(), value.refs()].concat(),
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_value_is_given_early_when_its_test_holds() {
    // Test: a value arrow of a string gives `'none'` when the text is empty and the text itself otherwise, printing
    // `if (text === '') { return 'none'; }` before `return text;`; one of `string | null` gives a bare `null` early.
    // Justification: the early return is the body's own value; a return of nothing, or of a value of another type,
    // would be a program TypeScript refuses, and a missing `if` would give the fallback always.
    let printed = |build: fn(
      &mut crate::rust::block::Block<
        '_,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    )
      -> std::result::Result<(), crate::error::build_error::BuildError>| {
      crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        build,
      )
      .map(|module| {
        crate::domain::compile_native::compile_native(module.module())
          .ts()
          .to_owned()
      })
    };
    std::assert_eq!(
      printed(|b| {
        let check = b
          .arrow1::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
            "text",
            |b, text| {
              b.give_if(&text.strict_eq(&b.string("")), &b.string("none"))?;
              std::result::Result::Ok((**text).clone())
            },
          )?;
        b.constant("check", &check)?;
        std::result::Result::Ok(())
      }),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const check = (text: string): string => {\n    if (text === '') {\n      return 'none';\n    }\n    return text;\n  };\n})();\n"
      ))
    );
    std::assert_eq!(
      printed(|b| {
        let check = b.arrow1::<
          crate::rust::ts_string::TsString,
          crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
          _,
        >("text", |b, text| {
          b.give_if(&text.strict_eq(&b.string("")), &b.null())?;
          std::result::Result::Ok(text.or_null())
        })?;
        b.constant("check", &check)?;
        std::result::Result::Ok(())
      }),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  const check = (text: string): string | null => {\n    if (text === '') {\n      return null;\n    }\n    return text;\n  };\n})();\n"
      ))
    );
  }

  #[test]
  fn a_test_or_value_read_after_its_block_closed_is_refused() {
    // Test: a value arrow whose `if` body keeps a string and a boolean, then, after the body has closed, gives the
    // string early or gives early on the boolean, is `OutOfScope` naming the one it read.
    // Justification: the early return reads its test and its value where it stands, so neither may outlive the
    // declaration it reads.
    let built = |give_value: bool| {
      crate::rust::script::Script::iife(
        crate::domain::artifact::script_kind::ScriptKind::Classic,
        crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
        |b| {
          let check = b
            .arrow1::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
              "text",
              |b, text| {
                let mut kept = std::option::Option::None;
                b.if_(&b.boolean(true), |h| {
                  let word = h.constant("word", &h.string("x"))?;
                  let flag = h.constant("flag", &h.boolean(true))?;
                  kept = std::option::Option::Some((word, flag));
                  std::result::Result::Ok(())
                })?;
                if let std::option::Option::Some((word, flag)) = kept {
                  if give_value {
                    b.give_if(&b.boolean(true), &word)?;
                  } else {
                    b.give_if(&flag, &b.string("y"))?;
                  }
                }
                std::result::Result::Ok((**text).clone())
              },
            )?;
          b.constant("check", &check).map(|_| ())
        },
      )
      .map(|_| ())
    };
    std::assert_eq!(
      built(true),
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("word"),
      })
    );
    std::assert_eq!(
      built(false),
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("flag"),
      })
    );
  }
}
