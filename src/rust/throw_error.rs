//! `Block::throw_error`: `throw new Error(message);`, which ends its block (the owner's ruling "Typed throw of an
//! Error (Recommended)").
//!
//! Only an `Error` with a string message is thrown, never an arbitrary value, so what a `catch` receives from a typed
//! program is always an `Error`. The throw ends the block it is written in: nothing after it builds. A statement
//! after it, the `return` a value arrow appends after its body, and the step a walk body or a `when` arm ends in are
//! each refused with `BuildError::AfterThrow` when the script is built. That is a refusal and not a compile error
//! because the block is a `&mut Block` the author's closure keeps after the call, and no existing signature changes
//! to take it away. A throw that should happen only sometimes goes in an `if_`, whose block it ends.
//!
//! Revision History
//! - 2026-12-24T21:25:47Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): NEW.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `throw new Error(message);`: throws an `Error` built by `new_error` from `message`, and ends the block, so
  /// nothing after it builds. The statement reads what `message` reads.
  ///
  /// ```
  /// let program = typewright::rust::script::Script::iife(
  ///   typewright::rust::script_kind::ScriptKind::Classic,
  ///   typewright::rust::print_style::PrintStyle::SingleQuote,
  ///   |b| {
  ///     let empty = b.string("");
  ///     let text = b.string("draft");
  ///     let text = b.constant("text", &text)?;
  ///     b.if_(&text.strict_eq(&empty), |b| {
  ///       let reason = b.string("empty");
  ///       b.throw_error(&reason)
  ///     })
  ///   },
  /// )?;
  /// std::assert_eq!(
  ///   program.js(),
  ///   "(function () {\n  const text = 'draft';\n  if (text === '') {\n    throw new Error('empty');\n  }\n})();\n"
  /// );
  /// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
  /// ```
  ///
  /// # Errors
  ///
  /// `AfterThrow` when the block has already thrown; `OutOfScope` when `message` reads a declaration whose scope has
  /// closed; `Redeclared` when one of the script's own declarations holds the name `Error`.
  pub fn throw_error(
    &mut self,
    message: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let error = self.new_error(message)?;
    self.push(
      crate::domain::ts_module::stmt::Stmt::Throw(error.expr().clone()),
      error.refs(),
    )
  }
}

#[cfg(test)]
mod tests {
  type Block<'s, 'b, R> = crate::rust::block::Block<'s, 'b, R, crate::rust::in_page::InPage>;

  /// The script `build` writes, in the classic IIFE.
  fn script<F>(
    build: F,
  ) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>
  where
    F: for<'s> FnOnce(
      &mut Block<'s, '_, crate::rust::ts_void::TsVoid>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  #[test]
  fn a_throw_prints_throw_new_error_and_ends_the_root()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a root that declares `reason` and throws it prints `throw new Error(reason);` last, in TypeScript and
    // JavaScript alike, and the audit projection annotates only the constant.
    // Justification: the ruling's printed form is exactly `throw new Error(message);`, the construction of the global
    // `Error` with the message as its one argument; any other form would throw something else or nothing.
    let program = script(|b| {
      let text = b.string("stopped");
      let reason = b.constant("reason", &text)?;
      b.throw_error(&reason)
    })?;
    let printed =
      "(function () {\n  const reason = 'stopped';\n  throw new Error(reason);\n})();\n";
    std::assert_eq!(program.ts(), printed);
    std::assert_eq!(program.js(), printed);
    std::assert_eq!(
      crate::domain::compile_native::compile_native(program.module()).audit_ts(),
      "(function () {\n  const reason: string = 'stopped';\n  throw new Error(reason);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn nothing_builds_after_a_throw_in_its_block_and_its_enclosing_block_goes_on() {
    // Test: after a throw, a constant, a second throw, an `if_`, and the `return` of a value arrow whose body threw
    // are each refused with `AfterThrow`; a throw in an `if_` ends only the `if_`, so the root goes on after it.
    // Justification: a throw ends its block (the owner's ruling "Typed throw of an Error (Recommended)"); a statement
    // after it would never run, and the refusal is how the typed layer keeps a printed program free of one.
    let after = |follow: &dyn for<'s, 'b> Fn(
      &mut Block<'s, 'b, crate::rust::ts_void::TsVoid>,
    ) -> std::result::Result<
      (),
      crate::error::build_error::BuildError,
    >| {
      script(|b| {
        let text = b.string("stopped");
        b.throw_error(&text)?;
        follow(b)
      })
      .map(|program| std::string::String::from(program.js()))
    };
    let refused = std::result::Result::Err(crate::error::build_error::BuildError::AfterThrow);
    std::assert_eq!(
      after(&|b| {
        let text = b.string("later");
        b.constant("later", &text).map(|_| ())
      }),
      refused
    );
    std::assert_eq!(
      after(&|b| {
        let text = b.string("again");
        b.throw_error(&text)
      }),
      refused
    );
    std::assert_eq!(
      after(&|b| {
        let yes = b.boolean(true);
        b.if_(&yes, |_| std::result::Result::Ok(()))
      }),
      refused
    );
    let arrow = script(|b| {
      let check = b
        .arrow1::<crate::rust::ts_string::TsString, crate::rust::ts_string::TsString, _>(
          "text",
          |inner, text| {
            inner.throw_error(text)?;
            std::result::Result::Ok((**text).clone())
          },
        )?;
      b.constant("check", &check).map(|_| ())
    });
    std::assert_eq!(
      arrow.map(|program| std::string::String::from(program.js())),
      refused
    );
    let goes_on = script(|b| {
      let yes = b.boolean(true);
      b.if_(&yes, |inner| {
        let text = inner.string("inner");
        inner.throw_error(&text)
      })?;
      let text = b.string("after");
      b.constant("after", &text).map(|_| ())
    });
    std::assert_eq!(
      goes_on.map(|program| std::string::String::from(program.js())),
      std::result::Result::Ok(std::string::String::from(
        "(function () {\n  if (true) {\n    throw new Error('inner');\n  }\n  const after = 'after';\n})();\n"
      ))
    );
  }
}
