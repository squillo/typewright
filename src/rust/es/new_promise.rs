//! `Block::new_promise`: `new Promise(executor)`, the ES built-in `Promise` constructed from an executor whose
//! `resolve` takes the promise's value and whose `reject` takes only an `Error` (the owner's ruling "resolve + Error
//! reject (Recommended)").
//!
//! lib.es2015.promise.d.ts types the executor `(resolve: (value: T | PromiseLike<T>) => void, reject: (reason?: any)
//! => void) => void`. The typed layer narrows both parameters. `resolve` takes a settled `T`, never a promise to
//! adopt, and `reject` takes only an `Error`, so every rejection a typed program makes is an `Error`, as every throw
//! is (`Block::throw_error`), and lib's `reason?: any` never enters the typed layer. A promise that wraps a callback
//! API settles from inside the callback, where a throw does not reject. The executor is an `Ex` of a `PromiseExecutor<T>`,
//! usually a `void_arrow2` named `resolve` and `reject`, so the ES agreement check reads it as it reads `new_error`'s
//! message, through the alias.
//! TypeScript infers the promise's `T` from the executor's annotated `resolve`, so no type argument is printed.
//!
//! Revision History
//! - 2026-12-28T15:34:02Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): NEW.
//! - 2026-12-28T18:55:12Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): the executor is named `PromiseExecutor<T>`, so clippy's `type_complexity` holds.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `new Promise(executor)`: a `Promise<T>` that `executor` settles, by calling `resolve` with a `T` or `reject`
  /// with an `Error`, the overload `new <T>(executor)` of lib.es2015.promise.d.ts's `PromiseConstructor` with both
  /// executor parameters narrowed. `T` is settled (`Awaited<Value = T>`), as `then` requires, since JavaScript
  /// adopts a promise passed to `resolve`. Every place has `Promise`, so every block offers it. The global is read
  /// by its name, so the script holds `Promise` from then on (a later declaration of it is `Redeclared`). The value
  /// reads what `executor` reads.
  ///
  /// # Errors
  ///
  /// `Redeclared` when one of the script's own declarations holds the name `Promise`.
  pub fn new_promise<T: crate::rust::awaited::Awaited<Value = T>>(
    &mut self,
    executor: &crate::rust::ex::Ex<'s, crate::rust::es::promise_executor::PromiseExecutor<T>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::promise::Promise<T>>,
    crate::error::build_error::BuildError,
  > {
    self.global_construct(
      "Promise",
      std::vec![executor.expr().clone()],
      executor.refs(),
    )
  }
}

#[cfg(test)]
mod tests {
  type Block<'s, 'b> =
    crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, crate::rust::in_page::InPage>;
  type Settles<'s> = crate::rust::ex::Ex<
    's,
    crate::rust::fn2::Fn2<
      crate::rust::fn1::Fn1<crate::rust::ts_string::TsString, crate::rust::ts_void::TsVoid>,
      crate::rust::fn1::Fn1<crate::rust::es::error::Error, crate::rust::ts_void::TsVoid>,
      crate::rust::ts_void::TsVoid,
    >,
  >;

  /// The script `build` writes, in the classic IIFE.
  fn script<F>(
    build: F,
  ) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>
  where
    F: for<'s> FnOnce(
      &mut Block<'s, '_>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    crate::rust::script::Script::iife(
      crate::rust::script_kind::ScriptKind::Classic,
      crate::rust::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  /// An executor that resolves with `'ready'`, or, when `fails`, rejects with `new Error('stopped')`.
  fn executor<'s>(
    b: &mut Block<'s, '_>,
    fails: bool,
  ) -> std::result::Result<Settles<'s>, crate::error::build_error::BuildError> {
    b.void_arrow2(["resolve", "reject"], |b, resolve, reject| {
      if fails {
        let failure = b.new_error(&b.string("stopped"))?;
        b.run(&reject.call1(&failure))
      } else {
        b.run(&resolve.call1(&b.string("ready")))
      }
    })
  }

  #[test]
  fn a_promise_settles_through_its_typed_resolve_and_reject_and_holds_its_name()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a promise whose executor resolves with a string and one whose executor rejects with an `Error` print
    // `new Promise(..)` of the annotated executor, and the read holds `Promise` (a later declaration of it is
    // `Redeclared`); the JavaScript erases only the annotations.
    // Justification: TypeScript infers `Promise<string>` from the annotated `resolve`, and the reject annotation is the
    // only rejection a typed program can make; `new Promise(..)` reads whatever `Promise` names, so a later script
    // `const Promise` would make the read throw in its temporal dead zone.
    let program = script(|b| {
      let settles = executor(b, false)?;
      let ready = b.new_promise(&settles)?;
      b.constant("ready", &ready)?;
      let settles = executor(b, true)?;
      let stopped = b.new_promise(&settles)?;
      b.constant("stopped", &stopped)?;
      let one = b.number(1.0);
      std::assert_eq!(
        b.constant("Promise", &one).err(),
        std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
          ident: std::string::String::from("Promise"),
        })
      );
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      program.ts(),
      "(function () {\n  const ready = new Promise((resolve: (a: string) => void, reject: (a: Error) => void): void => {\n    resolve('ready');\n  });\n  const stopped = new Promise((resolve: (a: string) => void, reject: (a: Error) => void): void => {\n    reject(new Error('stopped'));\n  });\n})();\n"
    );
    std::assert_eq!(
      program.js(),
      "(function () {\n  const ready = new Promise((resolve, reject) => {\n    resolve('ready');\n  });\n  const stopped = new Promise((resolve, reject) => {\n    reject(new Error('stopped'));\n  });\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_promise_is_refused_while_the_script_holds_promise() {
    // Test: after `const Promise = 1;`, `new_promise` is `Redeclared` naming `Promise`, and the refused read prints
    // nothing.
    // Justification: there `new Promise(..)` would construct the script's number, a `TypeError` at run time typed as a
    // promise here; the read is refused where it is built (`Scope::ambient`), as a read of a held class name is.
    let mut refused = std::option::Option::None;
    let program = script(|b| {
      let one = b.number(1.0);
      b.constant("Promise", &one)?;
      let settles = executor(b, false)?;
      refused = b.new_promise(&settles).err();
      std::result::Result::Ok(())
    })
    .expect("the program builds once the read is refused");
    std::assert_eq!(
      refused,
      std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
        ident: std::string::String::from("Promise"),
      })
    );
    std::assert_eq!(
      program.js(),
      "(function () {\n  const Promise = 1;\n})();\n"
    );
  }

  #[test]
  fn a_promise_keeps_the_reads_of_its_executor() {
    // Test: an executor that reads an `if` body's `inner`, kept after the body closed, makes a promise declared
    // there `OutOfScope` naming `inner`.
    // Justification: the promise prints its executor, so it carries the executor's reads to every statement it
    // reaches; a promise that dropped them would let a statement outside the body print a name it cannot see.
    let built = script(|b| {
      let mut kept = std::option::Option::None;
      b.if_(&b.boolean(true), |inner| {
        let word = inner.constant("inner", &inner.string("gone"))?;
        kept = std::option::Option::Some(
          inner.void_arrow2(["resolve", "reject"], |b, resolve, _| {
            b.run(&resolve.call1(&*word))
          })?,
        );
        std::result::Result::Ok(())
      })?;
      match kept {
        std::option::Option::Some(settles) => {
          let promise = b.new_promise::<crate::rust::ts_string::TsString>(&settles)?;
          b.constant("promise", &promise).map(|_| ())
        }
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert!(
      std::matches!(
        built,
        std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope { .. })
      ),
      "{built:?}"
    );
  }
}
