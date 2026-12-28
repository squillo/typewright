//! `try { … } catch { … }` in the typed layer: the catch arm binds no name, so the thrown value is never read.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `try { attempt } catch { recover }`: `recover` runs only when `attempt` throws. Each arm builds in a scope of
  /// its own. The catch has no binding (the optional catch binding, ES2019), so what was thrown is never bound and
  /// cannot be read: a recovery degrades, it does not inspect.
  ///
  /// # Errors
  ///
  /// What either arm refuses.
  pub fn try_<F, G>(
    &mut self,
    attempt: F,
    recover: G,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
    G: FnOnce(
      &mut crate::rust::block::Block<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let (tried, mut free) = self.framed(|me| {
      let mut inner = me.child::<R>();
      attempt(&mut inner)?;
      std::result::Result::Ok(inner.into_stmts())
    })?;
    let (body, recovered) = self.framed(|me| {
      let mut inner = me.child::<R>();
      recover(&mut inner)?;
      std::result::Result::Ok(inner.into_stmts())
    })?;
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
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_try_prints_both_arms_and_a_catch_with_no_binding()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a try whose attempt declares a constant and whose recovery declares another prints
    // `try { … } catch { … }` with no catch binding, each arm's statement in its own block, in order.
    // Justification: the recovery must run only on a throw and must not see the thrown value; a swapped arm or a
    // dropped arm would print a different program.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        b.try_(
          |t| {
            let one = t.number(1.0);
            t.constant("tried", &one).map(|_| ())
          },
          |c| {
            let two = c.number(2.0);
            c.constant("recovered", &two).map(|_| ())
          },
        )
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  try {\n    const tried = 1;\n  } catch {\n    const recovered = 2;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
