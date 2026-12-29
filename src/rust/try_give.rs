//! `Block::try_give`: a value arrow's body ends in `try { …; return a; } catch { …; return b; }`, each arm giving the
//! body's value. The catch binds no name, as `Block::try_`'s does: a recovery degrades, it does not inspect.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): created.

impl<'s, 'b, U: crate::rust::value_ty::ValueTy, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, U, At>
{
  /// `try { attempt; return a; } catch { recover; return b; }`, where `a` is the value `attempt` gives and `b` the
  /// value `recover` gives: `recover` runs only when `attempt` throws. Each arm builds in a scope of its own, and the
  /// catch has no binding, so what was thrown is never read. Every path returns, so the try is its block's tail: the
  /// `TryGiven` it returns is what `Block::arrow1_given`, `arrow2_given`, `async_arrow1_given` and
  /// `async_arrow_given` take from their body, and anything built after it in this block is refused.
  ///
  /// # Errors
  ///
  /// What either arm refuses; `AfterThrow` when an arm gives its value after it threw; `AfterTryGive` when this block
  /// already ends in a try built here.
  pub fn try_give<F, G>(
    &mut self,
    attempt: F,
    recover: G,
  ) -> std::result::Result<
    crate::rust::try_given::TryGiven<'s, 'b, U>,
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
    G: FnOnce(
      &mut crate::rust::block::Block<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (tried, mut free) = self.framed(|me| returning(me, attempt))?;
    let (body, recovered) = self.framed(|me| returning(me, recover))?;
    free.extend(recovered);
    self.push(
      crate::domain::ts_module::stmt::Stmt::Try {
        block: tried,
        rest: crate::domain::ts_module::try_rest::TryRest::Catch(
          crate::domain::ts_module::try_rest::CatchClause {
            param: std::option::Option::None,
            body,
          },
        ),
      },
      &free,
    )?;
    std::result::Result::Ok(crate::rust::try_given::TryGiven::pushed())
  }
}

/// The statements of the arm `build` builds in a block of its own, ending in `return value;` for the value it gives.
fn returning<'s, U, At, F>(
  outer: &mut crate::rust::block::Block<'s, '_, U, At>,
  build: F,
) -> std::result::Result<
  std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  crate::error::build_error::BuildError,
>
where
  U: crate::rust::value_ty::ValueTy,
  At: crate::rust::place::Place,
  F: FnOnce(
    &mut crate::rust::block::Block<'s, '_, U, At>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, U>,
    crate::error::build_error::BuildError,
  >,
{
  let mut inner = outer.child::<U>();
  let value = build(&mut inner)?;
  inner.push(
    crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(value.expr().clone())),
    value.refs(),
  )?;
  std::result::Result::Ok(inner.into_stmts())
}

#[cfg(test)]
mod tests {
  /// What refuses a program that builds `check`, an arrow of a string whose body is a value try, in an `if`, and
  /// declares it at the root after the `if` closed. The attempt gives the `if`'s `fallback` when `attempt_reads`, else
  /// the text; the recovery gives `fallback` when `recover_reads`, else `'none'`.
  fn escaped(
    attempt_reads: bool,
    recover_reads: bool,
  ) -> std::option::Option<crate::error::build_error::BuildError> {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let mut kept = std::option::Option::None;
        let yes = b.boolean(true);
        b.if_(&yes, |then| {
          let none = then.string("none");
          let fallback = then.constant("fallback", &none)?;
          kept = std::option::Option::Some(then.arrow1_given::<
            crate::rust::ts_string::TsString,
            crate::rust::ts_string::TsString,
            _,
          >("text", |body, text| {
            body.try_give(
              |_| {
                std::result::Result::Ok(if attempt_reads {
                  (*fallback).clone()
                } else {
                  (**text).clone()
                })
              },
              |r| {
                std::result::Result::Ok(if recover_reads {
                  (*fallback).clone()
                } else {
                  r.string("none")
                })
              },
            )
          })?);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(check) => b.constant("check", &check).map(|_| ()),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    )
    .err()
  }

  #[test]
  fn a_value_try_ends_an_arrows_body_each_arm_returning_its_value()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an arrow whose body is a value try prints a block body whose one statement is
    // `try { if (…) { throw …; } return text; } catch { return 'none'; }`, with the arrow's annotations in TypeScript
    // and none in JavaScript, no catch binding, and no `return` after the try.
    // Justification: every path of the body returns a string, so the arrow needs no final value; a dropped arm, a
    // dropped return or a catch binding would print another program.
    let program = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let check = b
          .arrow1_given::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
            "text",
            |body, text| {
              body.try_give(
                |attempt| {
                  let empty = attempt.string("");
                  attempt.if_(&text.strict_eq(&empty), |then| {
                    let reason = then.string("empty");
                    then.throw_error(&reason)
                  })?;
                  std::result::Result::Ok((**text).clone())
                },
                |recover| std::result::Result::Ok(recover.string("none")),
              )
            },
          )?;
        b.constant("check", &check).map(|_| ())
      },
    )?;
    std::assert_eq!(
      program.ts(),
      "(function () {\n  const check = (text: string): string => {\n    try {\n      if (text === '') {\n        throw new Error('empty');\n      }\n      return text;\n    } catch {\n      return 'none';\n    }\n  };\n})();\n"
    );
    std::assert_eq!(
      program.js(),
      "(function () {\n  const check = (text) => {\n    try {\n      if (text === '') {\n        throw new Error('empty');\n      }\n      return text;\n    } catch {\n      return 'none';\n    }\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn what_is_built_after_a_value_try_is_refused() {
    // Test: a statement after `try_give` in a given body, a second `try_give`, and the value an `arrow1` body gives after
    // a `try_give` are each refused with `AfterTryGive`.
    // Justification: both arms of the try return, so anything after it would never run; it is the body's tail.
    let after_statement = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.arrow1_given::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
          "text",
          |body, text| {
            let given = body.try_give(
              |_| std::result::Result::Ok((**text).clone()),
              |r| std::result::Result::Ok(r.string("none")),
            )?;
            let late = body.string("late");
            body.constant("late", &late)?;
            std::result::Result::Ok(given)
          },
        )
        .map(|_| ())
      },
    )
    .err();
    let second_try = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.arrow1_given::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
          "text",
          |body, text| {
            let _first = body.try_give(
              |_| std::result::Result::Ok((**text).clone()),
              |r| std::result::Result::Ok(r.string("none")),
            )?;
            body.try_give(
              |_| std::result::Result::Ok((**text).clone()),
              |r| std::result::Result::Ok(r.string("again")),
            )
          },
        )
        .map(|_| ())
      },
    )
    .err();
    let value_after = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.arrow1::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
          "text",
          |body, text| {
            let _given = body.try_give(
              |_| std::result::Result::Ok((**text).clone()),
              |r| std::result::Result::Ok(r.string("none")),
            )?;
            std::result::Result::Ok((**text).clone())
          },
        )
        .map(|_| ())
      },
    )
    .err();
    let refused = std::option::Option::Some(crate::error::build_error::BuildError::AfterTryGive);
    std::assert_eq!(after_statement, refused);
    std::assert_eq!(second_try, refused);
    std::assert_eq!(value_after, refused);
  }

  #[test]
  fn a_try_whose_attempt_returns_nothing_does_not_end_its_block()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: in a void arrow, a `try_` whose attempt ends in `return;` and whose catch is empty is followed by a
    // statement, which builds and prints after the try.
    // Justification: only a try whose attempt returns a value is a value try; this one falls through its catch, so
    // what follows it runs and must build.
    let program = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let quit = b.void_arrow1::<crate::rust::ts_number::TsNumber, _>("count", |body, _| {
          body.try_(|attempt| attempt.bail(), |_| std::result::Result::Ok(()))?;
          let late = body.number(3.0);
          body.constant("late", &late).map(|_| ())
        })?;
        b.constant("quit", &quit).map(|_| ())
      },
    )?;
    std::assert!(
      program.js().contains("  } catch {}\n    const late = 3;\n"),
      "{}",
      program.js()
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn each_arms_read_keeps_the_arrow_from_outliving_it() {
    // Test: an arrow whose attempt gives, or whose recovery gives, a constant of the `if` it was built in is refused
    // with `OutOfScope` when it is declared after the `if` closed, and one that reads only its own parameter is not.
    // Justification: an arm's value is read when the arrow runs, so the arrow reads it; an arrow that outlived what it
    // reads would print a reference to a name that is not in scope.
    let out_of_scope =
      std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("fallback"),
      });
    std::assert_eq!(escaped(true, false), out_of_scope);
    std::assert_eq!(escaped(false, true), out_of_scope);
    std::assert_eq!(escaped(false, false), std::option::Option::None);
  }
}
