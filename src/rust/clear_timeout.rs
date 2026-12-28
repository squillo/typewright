//! `Block::clear_timeout`: `clearTimeout(id);`, which cancels the timeout a `TimeoutId` names (tour gap G5).
//!
//! lib.dom.d.ts types the parameter as `number | undefined`, so any number may be passed there. This door takes only a
//! `TimeoutId`, the sealed id `Block::set_timeout` gives (the owner's ruling "Arrow-only, sealed id (Recommended)"): a
//! number, a string or `undefined` has no way in, so a script clears only a timer it scheduled. Clearing a timer that
//! has run or was cleared already does nothing, as lib.dom says.
//!
//! `clearTimeout` is read by its name as `setTimeout` is (`Block::global_read`, `Scope::ambient`), and its name is
//! spelled once, `host_member::CLEAR_TIMEOUT`: from its first read the script cannot declare `clearTimeout`, and a read
//! while the script's own declaration holds the name is `Redeclared`. Every place has it, so it asks no `Has<..>`.
//!
//! Revision History
//! - 2026-12-01T19:09:12Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Share the checked timer call with intervals.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `clearTimeout(id);`: cancels the timeout `id` names, if it has not run. `id` is a `TimeoutId` and nothing else,
  /// so a number is never passed. The statement reads every declaration `id` reads.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `id` reads a declaration whose scope has closed; `Redeclared` while one of the script's own
  /// declarations holds the name `clearTimeout`. `id` is checked before the global is read, so a refused call holds no
  /// name.
  pub fn clear_timeout(
    &mut self,
    id: &crate::rust::ex::Ex<'s, crate::rust::timeout_id::TimeoutId>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    self.clear_timer(crate::domain::ts_module::host_member::CLEAR_TIMEOUT, id)
  }
}

#[cfg(test)]
mod tests {
  type Block<'s, 'b> =
    crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, crate::rust::in_page::InPage>;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;

  /// A page script of `build`.
  fn page(
    build: impl for<'s> FnOnce(
      &mut Block<'s, '_>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  ) -> Built {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  #[test]
  fn a_clear_prints_clear_timeout_of_the_kept_id_as_a_statement()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an id kept in `pending` and cleared prints `clearTimeout(pending);` after the `const`, the same bytes in
    // both projections apart from the arrow's `: void`.
    // Justification: lib.dom.d.ts declares `clearTimeout(id)`, a call whose value is `void`, so the clear is a
    // statement of the one argument the id names.
    let module = page(|b| {
      let delay = b.number(300.0);
      let id = b.set_timeout(&delay, |_| std::result::Result::Ok(()))?;
      let pending = b.constant("pending", &id)?;
      b.clear_timeout(&pending)
    })?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const pending = setTimeout((): void => {}, 300);\n  clearTimeout(pending);\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const pending = setTimeout(() => {}, 300);\n  clearTimeout(pending);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_clear_read_reaches_the_arrow_around_it() {
    // Test: an arrow built inside an `if` body, whose body clears the body's `pending`, kept and declared after the
    // body closed, is `OutOfScope` naming `pending`.
    // Justification: the clear reads the id, so the arrow that clears it must not outlive the declaration that holds
    // it.
    let built = page(|b| {
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let delay = h.number(5.0);
        let id = h.set_timeout(&delay, |_| std::result::Result::Ok(()))?;
        let pending = h.constant("pending", &id)?;
        escaped = std::option::Option::Some(h.void_arrow(|inner| inner.clear_timeout(&pending))?);
        std::result::Result::Ok(())
      })?;
      match escaped {
        std::option::Option::Some(arrow) => b.constant("late", &arrow).map(|_| ()),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("pending"),
      })
    );
  }

  #[test]
  fn an_id_out_of_scope_is_refused_and_holds_no_name()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: clearing an id kept in an `if` body that has closed is `OutOfScope` naming it; afterwards the script may
    // still declare `clearTimeout`.
    // Justification: a refused call must not leave the global's name held, so the id is checked before the global is
    // read.
    page(|b| {
      let yes = b.boolean(true);
      let mut stale = std::option::Option::None;
      b.if_(&yes, |h| {
        let delay = h.number(5.0);
        let id = h.set_timeout(&delay, |_| std::result::Result::Ok(()))?;
        stale = std::option::Option::Some(h.constant("pending", &id)?);
        std::result::Result::Ok(())
      })?;
      if let std::option::Option::Some(pending) = stale {
        std::assert_eq!(
          b.clear_timeout(&pending),
          std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
            ident: std::string::String::from("pending"),
          })
        );
      }
      let one = b.number(1.0);
      b.constant("clearTimeout", &one)?;
      std::result::Result::Ok(())
    })?;
    std::result::Result::Ok(())
  }

  #[test]
  fn a_binding_named_clear_timeout_and_the_clear_refuse_each_other_in_either_order() {
    // Test: a script that declares `clearTimeout` and then clears is `Redeclared`; one that clears and then declares
    // `clearTimeout` is `Redeclared` too.
    // Justification: the clear prints the bare name `clearTimeout`, which would read the script's own declaration, so
    // the global's first read holds the name (the owner's ruling "Read holds the name").
    let refused = std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
      ident: std::string::String::from("clearTimeout"),
    });
    let declared_first = page(|b| {
      let one = b.number(1.0);
      b.constant("clearTimeout", &one)?;
      let id = b.set_timeout(&one, |_| std::result::Result::Ok(()))?;
      let pending = b.constant("pending", &id)?;
      b.clear_timeout(&pending)
    });
    std::assert_eq!(declared_first, refused);
    let read_first = page(|b| {
      let one = b.number(1.0);
      let id = b.set_timeout(&one, |_| std::result::Result::Ok(()))?;
      let pending = b.constant("pending", &id)?;
      b.clear_timeout(&pending)?;
      b.constant("clearTimeout", &one).map(|_| ())
    });
    std::assert_eq!(read_first, refused);
  }
}
