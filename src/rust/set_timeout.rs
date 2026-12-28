//! `Block::set_timeout`: `setTimeout((): void => { body }, delay)`, a typed void arrow run once after `delay`
//! milliseconds, which gives the timer's sealed `TimeoutId` (tour gap G5).
//!
//! lib.dom.d.ts types the handler as `TimerHandler`, `string | Function`, and a string handler is compiled and run as
//! script, so dom-gen excludes the generated `setTimeout` as a script sink (`dom-gen/exclusions.toml`). This door is
//! the typed layer's one way to it, and it takes neither (the owner's ruling "Arrow-only, sealed id (Recommended)"): the
//! callback is built by a Rust closure over a fresh `void` block, as `void_arrow` builds one, so it is an arrow of no
//! parameters that returns nothing, and a string, an arrow that returns a value or an arrow built elsewhere has no way
//! in. lib's trailing `...arguments: any[]` is not offered: the callback takes no parameter to receive them. The
//! callback's reads are the call's reads, as an arrow's are, so they reach every arrow around the call.
//!
//! `setTimeout` is a global the script reads by its name. It is read as a generated global is (`Block::global_read`,
//! `Scope::ambient`), and its name is spelled once, `host_member::SET_TIMEOUT`, which the capability table and the
//! examples read too. Its first read declares it in the root frame, so the script cannot declare `setTimeout`
//! afterwards, and a read while the script's own declaration holds the name is `Redeclared`.
//!
//! Every place has timers: lib.dom.d.ts and lib.webworker.d.ts both declare `setTimeout`, and the capability table
//! files it under `Timers`, which a page, a content script, a service worker and a worker all have. So the door asks no
//! `Has<..>`, and a script any `Script` constructor builds may use it. The callback's block keeps the script's place,
//! so in a worker it still has no `document`.
//!
//! Revision History
//! - 2026-12-01T19:07:51Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Share the checked timer call with intervals.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `setTimeout((): void => { body }, delay)`: runs the arrow `body` builds once, `delay` milliseconds from now, and
  /// gives the timer's id, a `TimeoutId` that only `clear_timeout` takes. `body` builds a fresh `void` block, so the
  /// callback is a typed arrow of no parameters that returns nothing. Run the call as a statement, or keep the id in a
  /// `const` to clear it later. The value reads every declaration the callback and `delay` read.
  ///
  /// # Errors
  ///
  /// `OutOfScope` when `delay` reads a declaration whose scope has closed; `Redeclared` while one of the script's own
  /// declarations holds the name `setTimeout`; and whatever `body` refuses. `delay` is checked before the callback is
  /// built and the global is read after it, so a refused call holds no name.
  pub fn set_timeout<F>(
    &mut self,
    delay: &crate::rust::ex::Ex<'s, crate::rust::ts_number::TsNumber>,
    body: F,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, crate::rust::timeout_id::TimeoutId>,
    crate::error::build_error::BuildError,
  >
  where
    F: FnOnce(
      &mut crate::rust::block::Block<'s, '_, crate::rust::ts_void::TsVoid, At>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    self.set_timer(
      crate::domain::ts_module::host_member::SET_TIMEOUT,
      delay,
      body,
    )
  }
}

#[cfg(test)]
mod tests {
  type Block<'s, 'b, At> = crate::rust::block::Block<'s, 'b, crate::rust::ts_void::TsVoid, At>;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;

  /// A page script of `build`.
  fn page(
    build: impl for<'s> FnOnce(
      &mut Block<'s, '_, crate::rust::in_page::InPage>,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  ) -> Built {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  /// `name`'s refusal as a name the script's own declaration already holds.
  fn redeclared(name: &str) -> crate::error::build_error::BuildError {
    crate::error::build_error::BuildError::Redeclared {
      ident: std::string::String::from(name),
    }
  }

  /// `name`'s refusal as a read of a declaration whose scope has closed.
  fn out_of_scope(name: &str) -> crate::error::build_error::BuildError {
    crate::error::build_error::BuildError::OutOfScope {
      ident: std::string::String::from(name),
    }
  }

  /// Schedules an empty callback ten milliseconds ahead, keeps its id in `pending`, and clears it: the same statements
  /// in any place.
  fn schedule_and_clear<At: crate::rust::place::Place>(
    b: &mut Block<'_, '_, At>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    let ten = b.number(10.0);
    let id = b.set_timeout(&ten, |_| std::result::Result::Ok(()))?;
    let pending = b.constant("pending", &id)?;
    b.clear_timeout(&pending)
  }

  #[test]
  fn a_timeout_prints_lib_spelling_with_the_arrow_first_and_its_id_is_a_number_in_the_audit()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an id kept in `pending` prints `const pending = setTimeout((): void => { ... }, 300);`, the arrow's body
    // inside it; a call run as a statement prints `setTimeout((): void => {}, 0);`; the JavaScript erases `: void`;
    // and the audit projection spells `pending` as `number`.
    // Justification: lib.dom.d.ts declares `setTimeout(handler, timeout)`, the handler first, and gives a `number`, so
    // the audit projection must say `number` for `tsc` to check the kept id as lib types it.
    let module = page(|b| {
      let delay = b.number(300.0);
      let id = b.set_timeout(&delay, |inner| {
        let yes = inner.boolean(true);
        inner.constant("done", &yes)?;
        std::result::Result::Ok(())
      })?;
      b.constant("pending", &id)?;
      let now = b.number(0.0);
      let fired = b.set_timeout(&now, |_| std::result::Result::Ok(()))?;
      b.run(&fired)
    })?;
    let artifact = crate::domain::compile_native::compile_native(module.module());
    std::assert_eq!(
      artifact.ts(),
      "(function () {\n  const pending = setTimeout((): void => {\n    const done = true;\n  }, 300);\n  setTimeout((): void => {}, 0);\n})();\n"
    );
    std::assert_eq!(
      artifact.js(),
      "(function () {\n  const pending = setTimeout(() => {\n    const done = true;\n  }, 300);\n  setTimeout(() => {}, 0);\n})();\n"
    );
    std::assert_eq!(
      artifact.audit_ts(),
      "(function () {\n  const pending: number = setTimeout((): void => {\n    const done: boolean = true;\n  }, 300);\n  setTimeout((): void => {}, 0);\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_callback_read_reaches_the_arrow_around_the_call() {
    // Test: an arrow built inside an `if` body, whose body schedules a callback that reads the body's `x`, kept and
    // declared after the body closed, is `OutOfScope` naming `x`.
    // Justification: the callback runs later, inside whatever arrow scheduled it, so its reads are the call's reads
    // and reach every frame around it, as a nested arrow's do; dropping them would let the outer arrow outlive `x`.
    let built = page(|b| {
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let one = h.number(1.0);
        let x = h.constant("x", &one)?;
        escaped = std::option::Option::Some(h.void_arrow(|inner| {
          let delay = inner.number(5.0);
          let id = inner.set_timeout(&delay, |callback| callback.run(&x))?;
          inner.run(&id)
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

  #[test]
  fn a_delay_read_reaches_the_arrow_around_the_call() {
    // Test: an arrow built inside an `if` body, whose body schedules an empty callback after the body's `wait`, kept
    // and declared after the body closed, is `OutOfScope` naming `wait`.
    // Justification: the delay is an operand of the call, so its reads are the call's reads, as the callback's are.
    let built = page(|b| {
      let yes = b.boolean(true);
      let mut escaped = std::option::Option::None;
      b.if_(&yes, |h| {
        let five = h.number(5.0);
        let wait = h.constant("wait", &five)?;
        escaped = std::option::Option::Some(h.void_arrow(|inner| {
          let id = inner.set_timeout(&wait, |_| std::result::Result::Ok(()))?;
          inner.run(&id)
        })?);
        std::result::Result::Ok(())
      })?;
      match escaped {
        std::option::Option::Some(arrow) => b.constant("late", &arrow).map(|_| ()),
        std::option::Option::None => std::result::Result::Ok(()),
      }
    });
    std::assert_eq!(built, std::result::Result::Err(out_of_scope("wait")));
  }

  #[test]
  fn a_delay_out_of_scope_is_refused_by_the_call_and_holds_no_name()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `set_timeout` with a delay declared in an `if` body that has closed is `OutOfScope` naming it, from the call
    // itself; afterwards the script may still declare `setTimeout`.
    // Justification: a refused call must not leave the global's name held, as a refused construction leaves no class
    // name held, so the delay is checked before the global is read.
    page(|b| {
      let yes = b.boolean(true);
      let mut stale = std::option::Option::None;
      b.if_(&yes, |h| {
        let five = h.number(5.0);
        stale = std::option::Option::Some(h.constant("wait", &five)?);
        std::result::Result::Ok(())
      })?;
      if let std::option::Option::Some(wait) = stale {
        let refused = b.set_timeout(&wait, |_| std::result::Result::Ok(()));
        std::assert_eq!(
          refused.err(),
          std::option::Option::Some(out_of_scope("wait"))
        );
      }
      let one = b.number(1.0);
      b.constant("setTimeout", &one)?;
      std::result::Result::Ok(())
    })?;
    std::result::Result::Ok(())
  }

  #[test]
  fn a_binding_named_set_timeout_and_the_call_refuse_each_other_in_either_order() {
    // Test: a script that declares `setTimeout` and then schedules is `Redeclared`; one that schedules and then
    // declares `setTimeout`, in the root or inside an arrow, is `Redeclared` too.
    // Justification: the call prints the bare name `setTimeout`, which would read the script's own declaration, so the
    // global's first read holds the name in the root frame, as a generated global's does (the owner's ruling "Read holds
    // the name").
    let declared_first = page(|b| {
      let one = b.number(1.0);
      b.constant("setTimeout", &one)?;
      let id = b.set_timeout(&one, |_| std::result::Result::Ok(()))?;
      b.run(&id)
    });
    std::assert_eq!(
      declared_first,
      std::result::Result::Err(redeclared("setTimeout"))
    );
    let read_first = page(|b| {
      let one = b.number(1.0);
      let id = b.set_timeout(&one, |_| std::result::Result::Ok(()))?;
      b.run(&id)?;
      b.constant("setTimeout", &one).map(|_| ())
    });
    std::assert_eq!(
      read_first,
      std::result::Result::Err(redeclared("setTimeout"))
    );
    let read_inside = page(|b| {
      let arrow = b.void_arrow(|inner| {
        let one = inner.number(1.0);
        let id = inner.set_timeout(&one, |_| std::result::Result::Ok(()))?;
        inner.run(&id)
      })?;
      b.run(&arrow)?;
      let one = b.number(1.0);
      b.constant("setTimeout", &one).map(|_| ())
    });
    std::assert_eq!(
      read_inside,
      std::result::Result::Err(redeclared("setTimeout"))
    );
  }

  #[test]
  fn every_place_builds_the_same_timer_bytes_and_each_passes_the_audit_everywhere()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: the same scheduling and clearing, built by each of the four `Script` constructors, prints the same bytes,
    // and each module passes the capability audit for all four environments.
    // Justification: lib.dom.d.ts and lib.webworker.d.ts both declare the timers and the capability table gives every
    // environment `Timers`, so the door asks no `Has<..>`; the audit, a walk of the finished module, is the second
    // guard and must agree that a timer program runs in a page, a content script, a service worker and a worker.
    let kind = crate::domain::artifact::script_kind::ScriptKind::Classic;
    let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let modules = [
      crate::rust::script::Script::iife(kind, style, schedule_and_clear)?,
      crate::rust::script::Script::content_script_iife(kind, style, schedule_and_clear)?,
      crate::rust::script::Script::service_worker_iife(kind, style, schedule_and_clear)?,
      crate::rust::script::Script::worker_iife(kind, style, schedule_and_clear)?,
    ];
    for module in &modules {
      std::assert_eq!(
        crate::domain::compile_native::compile_native(module.module()).ts(),
        "(function () {\n  const pending = setTimeout((): void => {}, 10);\n  clearTimeout(pending);\n})();\n"
      );
      for environment in crate::domain::environment::target_environment::Environment::ALL {
        std::assert!(
          crate::domain::environment::audit::audit(
            module.module(),
            environment,
            &crate::adapters::chromium_scripting::ChromiumScripting,
          )
          .is_ok(),
          "{environment}"
        );
      }
    }
    std::result::Result::Ok(())
  }
}
