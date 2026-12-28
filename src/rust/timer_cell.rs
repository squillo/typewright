//! `TimerCell<'s>`: the one binding the typed layer reassigns, a timer's id that outlives the call that scheduled it
//! (tour gap G6).
//!
//! A debounce schedules a timeout and, on the next call, clears it and schedules another, so the id must outlive the
//! call that made it, and no `const` can hold it. the owner's ruling "Sealed timer cell (Recommended)" makes that the one
//! exception to "bindings are `const`": `Block::timer_cell` declares `let timer: number = 0;`, and the cell's ONLY
//! operations are restart, `clearTimeout(timer); timer = setTimeout((): void => { ... }, delay);` (`Block::restart`),
//! and cancel, `clearTimeout(timer);` (`Block::cancel`). The `let` is annotated from `TimeoutId`, lib's `number`, and
//! starts at `0`, which no timer has, so a first cancel clears nothing.
//!
//! The cell is a handle, not a value. It has no `Deref`, no `Clone` and no accessor, so its value is never an `Ex` an
//! author can read, pass, compare or assign, and nothing can narrow it: the one reassignment is the restart's, which
//! writes an id `setTimeout` just gave. The model's `let` and assignment are reached through the cell alone; every
//! other binding the typed layer writes is a `const`. The cell's name is checked and declared as every binding name is
//! (`Scope::declare`), so a second declaration under one name is `Redeclared`, and an operation on a cell whose scope
//! has closed is `OutOfScope`. The operations read the cell, so an arrow that restarts or cancels it cannot outlive it.
//!
//! The operations are `Block` methods that take the cell by reference (`b.restart(&timer, &delay, |b| ...)`), not
//! methods of the cell that take the block, as every statement the typed layer writes is a `Block` method over the
//! handles it reads (`b.run(&x)`, `b.clear_timeout(&id)`): the block is where the statement goes, and the cell only
//! names what it reads.
//!
//! Revision History
//! - 2026-12-01T19:09:45Z @AI(typewright-v1 tour gap G6, on the owner's ruling "Sealed timer cell (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Index each sealed cell by its handle type.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A timer cell, `let name: number = 0;`, holding the id of the timeout it last scheduled. Only `Block::restart` and
/// `Block::cancel` use it.
pub struct TimerCell<'s, Id: crate::rust::ty::Ty = crate::rust::timeout_id::TimeoutId> {
  cell: crate::rust::var::Var<'s, Id>,
}

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `let name: number = 0;`: declares a timer cell named `name` and returns its handle. The annotation is
  /// `TimeoutId`'s spelling, lib's `number`.
  ///
  /// # Errors
  ///
  /// The identifier check's refusal (`BuildError::Ident`) for a name it refuses; `Redeclared` when the name is
  /// already visible.
  pub fn timer_cell(
    &mut self,
    name: &(impl crate::rust::binding_name::BindingName + ?Sized),
  ) -> std::result::Result<TimerCell<'s>, crate::error::build_error::BuildError> {
    self.new_timer_cell(name)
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

  /// `name`'s refusal as a read of a declaration whose scope has closed.
  fn out_of_scope(name: &str) -> crate::error::build_error::BuildError {
    crate::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from(name),
    }
  }

  #[test]
  fn a_cell_prints_an_annotated_let_and_its_restart_and_cancel_print_the_two_statements()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a cell `timer`, restarted with a callback after 300 and then cancelled, prints `let timer: number = 0;`,
    // `clearTimeout(timer);`, `timer = setTimeout((): void => { ... }, 300);` and `clearTimeout(timer);`; the
    // JavaScript erases `: number` and `: void`; the audit projection is the TypeScript with the callback's `const`
    // typed.
    // Justification: the owner's ruling "Sealed timer cell (Recommended)" fixes these bytes: the cell is lib's `number`,
    // starts at `0`, and the restart clears the pending timeout before it keeps the new id.
    let module = page(|b| {
      let timer = b.timer_cell("timer")?;
      b.restart(&timer, &b.number(300.0), |inner| {
        let yes = inner.boolean(true);
        inner.constant("done", &yes)?;
        std::result::Result::Ok(())
      })?;
      b.cancel(&timer)
    })?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  let timer: number = 0;\n  clearTimeout(timer);\n  timer = setTimeout((): void => {\n    const done = true;\n  }, 300);\n  clearTimeout(timer);\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  let timer = 0;\n  clearTimeout(timer);\n  timer = setTimeout(() => {\n    const done = true;\n  }, 300);\n  clearTimeout(timer);\n})();\n"
    );
    std::assert_eq!(
      artifact.audit_ts(),
      "(function () {\n  let timer: number = 0;\n  clearTimeout(timer);\n  timer = setTimeout((): void => {\n    const done: boolean = true;\n  }, 300);\n  clearTimeout(timer);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_cell_restarted_inside_a_listener_prints_the_debounce()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a cell declared in the root and restarted inside a click listener prints the cell, then the listener whose
    // body clears the cell and keeps a new timeout.
    // Justification: this is the debounce the tour's `autosave` needs; the cell lives in the root, outside every call
    // of the listener, so each click clears the timeout the click before it scheduled.
    let module = page(|b| {
      let timer = b.timer_cell("timer")?;
      let document = b.document();
      b.add_event_listener(
        &document,
        crate::rust::click::Click,
        "event",
        false,
        |listener, _event| {
          listener.restart(&timer, &listener.number(300.0), |_| {
            std::result::Result::Ok(())
          })
        },
      )
    })?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  let timer: number = 0;\n  document.addEventListener('click', (event: MouseEvent): void => {\n    clearTimeout(timer);\n    timer = setTimeout((): void => {}, 300);\n  }, false);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_cell_name_is_checked_and_declared_once_as_every_binding_name_is()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a second cell named `timer` is `Redeclared`, so is a `const` named `timer` after it, and so is a cell named
    // after a `const` already declared; a cell named `class` is refused as a `const` named `class` is.
    // Justification: the cell is a binding like any other, so the scope's no-redeclaration rule and the identifier
    // check apply to it unchanged; a second `let timer` would be an early error.
    page(|b| {
      let redeclared =
        std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
          ident: std::string::String::from("timer"),
        });
      b.timer_cell("timer")?;
      std::assert_eq!(b.timer_cell("timer").map(|_| ()), redeclared);
      let one = b.number(1.0);
      std::assert_eq!(b.constant("timer", &one).map(|_| ()), redeclared);
      b.constant("count", &one)?;
      std::assert_eq!(
        b.timer_cell("count").map(|_| ()),
        std::result::Result::Err(crate::error::build_error::BuildError::Redeclared {
          ident: std::string::String::from("count"),
        })
      );
      let keyword = b.constant("class", &one).map(|_| ());
      std::assert!(keyword.is_err());
      std::assert_eq!(b.timer_cell("class").map(|_| ()), keyword);
      std::result::Result::Ok(())
    })?;
    std::result::Result::Ok(())
  }

  #[test]
  fn a_cell_used_after_its_scope_closed_is_refused_and_writes_and_holds_nothing()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a cell declared in an `if` body that has closed is `OutOfScope` naming it when it is restarted and when it
    // is cancelled; neither refusal writes a statement, and afterwards the script may still declare `setTimeout` and
    // `clearTimeout`.
    // Justification: the cell is checked as every read is, before anything is built, so a stale cell neither prints a
    // half restart nor leaves a global's name held.
    let module = page(|b| {
      let yes = b.boolean(true);
      let mut stale = std::option::Option::None;
      b.if_(&yes, |h| {
        stale = std::option::Option::Some(h.timer_cell("timer")?);
        std::result::Result::Ok(())
      })?;
      if let std::option::Option::Some(timer) = stale {
        let delay = b.number(300.0);
        std::assert_eq!(
          b.restart(&timer, &delay, |_| std::result::Result::Ok(())),
          std::result::Result::Err(out_of_scope("timer"))
        );
        std::assert_eq!(
          b.cancel(&timer),
          std::result::Result::Err(out_of_scope("timer"))
        );
      }
      let one = b.number(1.0);
      b.constant("setTimeout", &one)?;
      b.constant("clearTimeout", &one)?;
      std::result::Result::Ok(())
    })?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  if (true) {\n    let timer: number = 0;\n  }\n  const setTimeout = 1;\n  const clearTimeout = 1;\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_arrow_that_restarts_or_cancels_a_cell_cannot_outlive_it() {
    // Test: an arrow built inside an `if` body that restarts the body's cell, and one that cancels it, each kept and
    // declared after the body closed, is `OutOfScope` naming the cell.
    // Justification: both operations read the cell, so an arrow that runs them later must not outlive the `let`.
    for cancel in [false, true] {
      let built = page(|b| {
        let yes = b.boolean(true);
        let mut escaped = std::option::Option::None;
        b.if_(&yes, |h| {
          let timer = h.timer_cell("timer")?;
          escaped = std::option::Option::Some(h.void_arrow(|inner| {
            if cancel {
              inner.cancel(&timer)
            } else {
              inner.restart(&timer, &inner.number(5.0), |_| std::result::Result::Ok(()))
            }
          })?);
          std::result::Result::Ok(())
        })?;
        match escaped {
          std::option::Option::Some(arrow) => b.constant("late", &arrow).map(|_| ()),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      });
      std::assert_eq!(
        built,
        std::result::Result::Err(out_of_scope("timer")),
        "{cancel}"
      );
    }
  }

  #[test]
  fn a_restart_callback_read_reaches_the_arrow_around_it() {
    // Test: with the cell in the root, an arrow built inside an `if` body that restarts the cell with a callback
    // reading the body's `x`, kept and declared after the body closed, is `OutOfScope` naming `x`.
    // Justification: the restart's assignment carries the callback, so the callback's reads are the statement's reads
    // and reach every frame around it, as `set_timeout`'s do.
    let built = page(|b| {
      let timer = b.timer_cell("timer")?;
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let one = h.number(1.0);
        let x = h.constant("x", &one)?;
        escaped = std::option::Option::Some(h.void_arrow(|inner| {
          inner.restart(&timer, &inner.number(5.0), |callback| callback.run(&x))
        })?);
        std::result::Result::Ok(())
      })?;
      match escaped {
        std::option::Option::Some(arrow) => b.constant("late", &arrow).map(|_| ()),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(built, std::result::Result::Err(out_of_scope("x")));
  }
}

// Replace the pending timeout.
mod restart;
// Clear the pending timeout.
mod cancel;

// Declare a cell that holds an interval handle.
mod interval_cell;
// Replace a running interval.
mod restart_interval;
// Cancel a running interval.
mod cancel_interval;

// Declare the private variable for a timer cell.
mod new_timer_cell;

// Clear a timer and assign its replacement in the same scope.
mod restart_timer;
