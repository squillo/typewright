//! `AsyncBlock::try_give`: an async arrow's body ends in `try { …; return a; } catch { …; return b; }`, each arm an
//! async body giving the body's value, so an `await` in the attempt that rejects is recovered by the catch. The catch
//! binds no name, as `AsyncBlock::try_`'s does.
//!
//! Revision History
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): created.

impl<'s, 'b, U: crate::rust::awaited::Awaited, At: crate::rust::place::Place>
  crate::rust::async_block::AsyncBlock<'s, 'b, U, At>
{
  /// `try { attempt; return a; } catch { recover; return b; }`, each arm an async body of its own scope: `recover`
  /// runs only when `attempt` throws or an awaited promise in it rejects. The catch has no binding. Every path returns,
  /// so the try is its body's tail: the `TryGiven` it returns is what `Block::async_arrow1_given` and
  /// `async_arrow_given` take from their body, and anything built after it in this body is refused.
  ///
  /// # Errors
  ///
  /// What either arm refuses; `AfterThrow` when an arm gives its value after it threw; `AfterTryGive` when this body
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
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
    G: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
    ) -> std::result::Result<
      crate::rust::ex::Ex<'s, U>,
      crate::error::build_error::BuildError,
    >,
  {
    let (tried, mut free) = self.block.framed(|me| returning(me, attempt))?;
    let (body, recovered) = self.block.framed(|me| returning(me, recover))?;
    free.extend(recovered);
    self.block.push(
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

/// The statements of the async arm `build` builds in a body of its own, ending in `return value;` for the value it
/// gives.
fn returning<'s, U, At, F>(
  outer: &mut crate::rust::block::Block<'s, '_, U, At>,
  build: F,
) -> std::result::Result<
  std::vec::Vec<crate::domain::ts_module::stmt::Stmt>,
  crate::error::build_error::BuildError,
>
where
  U: crate::rust::awaited::Awaited,
  At: crate::rust::place::Place,
  F: FnOnce(
    &mut crate::rust::async_block::AsyncBlock<'s, '_, U, At>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, U>,
    crate::error::build_error::BuildError,
  >,
{
  let mut inner = crate::rust::async_block::AsyncBlock {
    block: outer.child::<U>(),
  };
  let value = build(&mut inner)?;
  inner.block.push(
    crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(value.expr().clone())),
    value.refs(),
  )?;
  std::result::Result::Ok(inner.block.into_stmts())
}

#[cfg(test)]
mod tests {
  /// What refuses a program that builds `settle`, an async arrow of a string promise whose body is a value try, in an
  /// `if`, and declares it at the root after the `if` closed. The attempt gives the `if`'s `fallback` when
  /// `attempt_reads`, else the awaited value; the recovery gives `fallback` when `recover_reads`, else `'rejected'`.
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
          kept =
            std::option::Option::Some(then.async_arrow1_given::<crate::rust::promise::Promise<
              crate::rust::ts_string::TsString,
            >, crate::rust::ts_string::TsString, _>(
              "pending",
              |body, pending| {
                body.try_give(
                  |a| {
                    let value = a.await_const("value", pending)?;
                    std::result::Result::Ok(if attempt_reads {
                      (*fallback).clone()
                    } else {
                      (*value).clone()
                    })
                  },
                  |r| {
                    std::result::Result::Ok(if recover_reads {
                      (*fallback).clone()
                    } else {
                      r.body().string("rejected")
                    })
                  },
                )
              },
            )?);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(settle) => b.constant("settle", &settle).map(|_| ()),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    )
    .err()
  }

  #[test]
  fn an_async_value_try_awaits_in_its_attempt_and_gives_a_value_on_rejection()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an async arrow whose body is a value try prints `async (pending: Promise< string>): Promise< string> =>` and a
    // block body whose one statement is `try { const value = await pending; return value; } catch { return 'rejected'; }`,
    // with no catch binding and no `return` after the try.
    // Justification: a rejected `await` in the attempt throws into the catch, so every path returns a string and the
    // promise always fulfils with one; a dropped arm or return would print another program.
    let program = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let settle = b.async_arrow1_given::<
          crate::rust::promise::Promise<crate::rust::ts_string::TsString>,
          crate::rust::ts_string::TsString,
          _,
        >("pending", |body, pending| {
          body.try_give(
            |attempt| {
              let value = attempt.await_const("value", pending)?;
              std::result::Result::Ok((*value).clone())
            },
            |recover| std::result::Result::Ok(recover.body().string("rejected")),
          )
        })?;
        b.constant("settle", &settle).map(|_| ())
      },
    )?;
    std::assert_eq!(
      program.ts(),
      "(function () {\n  const settle = async (pending: Promise< string>): Promise< string> => {\n    try {\n      const value = await pending;\n      return value;\n    } catch {\n      return 'rejected';\n    }\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn each_async_arms_read_keeps_the_arrow_from_outliving_it() {
    // Test: an async arrow whose attempt gives, or whose recovery gives, a constant of the `if` it was built in is
    // refused with `OutOfScope` when it is declared after the `if` closed, and one that reads only its own promise is
    // not.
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
