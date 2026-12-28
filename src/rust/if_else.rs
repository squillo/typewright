//! `if (test) { … } else { … }` in the typed layer, beside `Block::if_`.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `if (test) { then } else { otherwise }`: each arm builds in a scope of its own, and exactly one runs.
  ///
  /// # Errors
  ///
  /// A test that reads a declaration out of scope, or what either arm refuses.
  pub fn if_else<F, G>(
    &mut self,
    test: &crate::rust::ex::Ex<'s, crate::rust::ts_boolean::TsBoolean>,
    then: F,
    otherwise: G,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
    G: FnOnce(
      &mut crate::rust::block::Block<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.scope.check(test.refs())?;
    let (consequent, from_then) = self.framed(|me| {
      let mut inner = me.child::<R>();
      then(&mut inner)?;
      std::result::Result::Ok(inner.into_stmts())
    })?;
    let (alternate, from_otherwise) = self.framed(|me| {
      let mut inner = me.child::<R>();
      otherwise(&mut inner)?;
      std::result::Result::Ok(inner.into_stmts())
    })?;
    let refs = [test.refs(), &from_then, &from_otherwise].concat();
    self.push(
      crate::domain::ts_module::stmt::Stmt::If {
        test: test.expr().clone(),
        consequent,
        alternate: std::option::Option::Some(alternate),
      },
      &refs,
    )
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_if_else_prints_the_test_and_each_arm_in_order()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `if (true) { const yes = 1; } else { const no = 2; }` prints with the consequent first and the
    // alternate after `else`.
    // Justification: a swapped or dropped arm runs the other branch's code.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let test = b.boolean(true);
        b.if_else(
          &test,
          |t| {
            let one = t.number(1.0);
            t.constant("yes", &one).map(|_| ())
          },
          |e| {
            let two = e.number(2.0);
            e.constant("no", &two).map(|_| ())
          },
        )
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).js(),
      "(function () {\n  if (true) {\n    const yes = 1;\n  } else {\n    const no = 2;\n  }\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
