//! `AsyncBlock::try_`: `try { … } catch { … }` in an async body, so an `await` in the attempt that rejects, or a
//! check that throws, is recovered by the catch. The catch binds no name, as `Block::try_`'s does.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::async_block::AsyncBlock<'s, 'b, R, At>
{
  /// `try { attempt } catch { recover }`, each arm an async body of its own scope: `recover` runs only when
  /// `attempt` throws or an awaited promise in it rejects.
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
      &mut crate::rust::async_block::AsyncBlock<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
    G: FnOnce(
      &mut crate::rust::async_block::AsyncBlock<'s, '_, R, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    let (tried, mut free) = self.block.framed(|me| {
      let mut inner = crate::rust::async_block::AsyncBlock {
        block: me.child::<R>(),
      };
      attempt(&mut inner)?;
      std::result::Result::Ok(inner.block.into_stmts())
    })?;
    let (body, recovered) = self.block.framed(|me| {
      let mut inner = crate::rust::async_block::AsyncBlock {
        block: me.child::<R>(),
      };
      recover(&mut inner)?;
      std::result::Result::Ok(inner.block.into_stmts())
    })?;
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
    )
  }
}
