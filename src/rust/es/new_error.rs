//! `Block::new_error`: `new Error(message)`, the ES built-in `Error` constructed from a string message.
//!
//! Revision History
//! - 2026-12-24T21:25:19Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Typed throw of an Error (Recommended)"): NEW (on the owner's ruling "Hand-typed, lib-checked (Recommended)" too: dom-gen's ES agreement check reads its class and its signature).
//! - 2026-12-24T22:04:25Z @AI(typewright-v1 0.2.0 Phase D step (b), lane take-in): three tests appended last: `new_error` and `throw_error` hold `Error` from their first read, each is `Redeclared` while the script holds `Error`, and each keeps the reads of its message.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `new Error(message)`: an `Error` whose `message` is `message`, the overload `new (message?: string): Error` of
  /// lib.es5.d.ts's `ErrorConstructor`. Every place has `Error`, so every block offers it. The global is read by its
  /// name, so the script holds `Error` from then on (a later declaration of it is `Redeclared`). The value reads what
  /// `message` reads. `throw_error` throws one.
  ///
  /// # Errors
  ///
  /// `Redeclared` when one of the script's own declarations holds the name `Error`.
  pub fn new_error(
    &mut self,
    message: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::es::error::Error>,
    crate::error::build_error::BuildError,
  > {
    self.global_construct("Error", std::vec![message.expr().clone()], message.refs())
  }
}

#[cfg(test)]
mod tests {
  type Block<'s, 'b> =
    crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, crate::rust::in_page::InPage>;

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

  /// `Redeclared` naming `Error`.
  fn redeclared() -> std::option::Option<crate::error::build_error::BuildError> {
    std::option::Option::Some(crate::error::build_error::BuildError::Redeclared {
      ident: std::string::String::from("Error"),
    })
  }

  #[test]
  fn an_error_holds_its_name_from_its_first_read()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `new Error('a')` built inside an `if` body makes a declaration of `Error` there `Redeclared`, and after the
    // body closed, in the root too; a later `new_error` and a `throw_error` read the same held name and print it.
    // Justification: `new Error(..)` reads whatever `Error` names where it runs, so a script `const Error` declared
    // after it would make the read throw in its temporal dead zone or construct a number. The read holds `Error` in
    // the root frame (`Scope::ambient`), which no frame's closing releases, as `String` and `Date` are held.
    let program = script(|b| {
      let one = b.number(1.0);
      b.if_(&b.boolean(true), |inner| {
        let failure = inner.new_error(&inner.string("a"))?;
        inner.constant("failure", &failure)?;
        std::assert_eq!(
          inner.constant("Error", &inner.number(2.0)).err(),
          redeclared()
        );
        std::result::Result::Ok(())
      })?;
      std::assert_eq!(b.constant("Error", &one).err(), redeclared());
      let again = b.new_error(&b.string("b"))?;
      b.constant("again", &again)?;
      b.throw_error(&b.string("c"))
    })?;
    std::assert_eq!(
      program.js(),
      "(function () {\n  if (true) {\n    const failure = new Error('a');\n  }\n  const again = new Error('b');\n  throw new Error('c');\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_error_is_refused_while_the_script_holds_error() {
    // Test: after `const Error = 1;`, `new_error` and `throw_error` are each `Redeclared` naming `Error`, and the
    // refused read prints nothing.
    // Justification: there `new Error(..)` would construct the script's number, a `TypeError` at run time typed as an
    // `Error` here; the read is refused where it is built (`Scope::ambient`), as a read of a held class name is.
    for throw in [false, true] {
      let mut refused = std::option::Option::None;
      let program = script(|b| {
        let one = b.number(1.0);
        b.constant("Error", &one)?;
        let message = b.string("late");
        refused = if throw {
          b.throw_error(&message).err()
        } else {
          b.new_error(&message).err()
        };
        std::result::Result::Ok(())
      })
      .expect("the program builds once the read is refused");
      std::assert_eq!(refused, redeclared(), "throw {throw}");
      std::assert_eq!(
        program.js(),
        "(function () {\n  const Error = 1;\n})();\n",
        "throw {throw}"
      );
    }
  }

  #[test]
  fn an_error_keeps_the_reads_of_its_message() {
    // Test: a message read from an `if` body's `inner`, kept after the body closed, makes a `new_error` declared there
    // and a `throw_error` each `OutOfScope` naming `inner`.
    // Justification: the error prints its message, so it carries the message's reads to every statement it reaches;
    // an error that dropped them would let a statement outside the body print a name it cannot see.
    for throw in [false, true] {
      let built = script(|b| {
        let mut kept = std::option::Option::None;
        b.if_(&b.boolean(true), |inner| {
          kept = std::option::Option::Some(inner.constant("inner", &inner.string("gone"))?);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(message) if throw => b.throw_error(&message),
          std::option::Option::Some(message) => {
            let failure = b.new_error(&message)?;
            b.constant("failure", &failure).map(|_| ())
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      });
      std::assert_eq!(
        built.err(),
        std::option::Option::Some(crate::error::build_error::BuildError::OutOfScope {
          ident: std::string::String::from("inner"),
        }),
        "throw {throw}"
      );
    }
  }
}
