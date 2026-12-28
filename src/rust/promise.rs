//! `Promise<T>`: TypeScript's `Promise<T>`, and its one handled-rejection form.
//!
//! `ts_type` is `Promise<T>` of `T`'s spelling (the owner's ruling "Spell it"); every value is spelled (the owner's
//! ruling "Spell all (Recommended)"), and a promise of a decoded record is spelled by `spelling`, with the record's
//! declarations. `then` is offered for `Promise<T>` when `T` is already settled, with a
//! `(value: T) => void` handler only (the owner's ruling "Exact `then`"); its result is exactly `Promise<void>`, the
//! promise `catch` is offered on. `catch` is offered for `Promise<void>` with a `() => void` handler only, the form
//! whose result type is exactly `Promise<void>`. A wider `then` or `catch` needs a value-returning arrow or a union
//! result and is a later addition. A promise never `widens` (`Ty`'s default): it is never an object or array literal.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. `catch` for `Promise<void>`.
//! - 2026-10-23T14:25:04Z @AI(typewright-v1 production readiness): the same annotation-contract test.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's rulings "Spell it" and "Exact `then`"): `ts_type` spells `Promise<T>` from `T`'s spelling; `then`, appended LAST; the spelling test is re-pinned by the first ruling and renamed for what it now pins; the `then` tests, appended LAST.
//! - 2026-11-29T17:38:20Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): Require the fulfilment parameter to equal the adopted value.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `Promise<T>` of the value's spelling with the declarations it names, and `LOCAL`, the value's, appended last; the doc says every value is spelled; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins `Promise<EventTarget>` in place of `None`, and the test is renamed for what it pins.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// `Promise<T>`.
#[derive(Debug)]
pub struct Promise<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for Promise<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for Promise<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <T as crate::rust::ty::Ty>::spelling()?.map(crate::domain::ts_module::types::TsType::promise),
    )
  }

  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
}

impl<T: crate::rust::ty::Ty> crate::rust::non_null::NonNull for Promise<T> {}

impl<'s> crate::rust::ex::Ex<'s, Promise<crate::rust::ts_void::TsVoid>> {
  /// `self.catch(handler)`: a rejection is handled, never reported unhandled.
  pub fn catch(
    &self,
    handler: &crate::rust::ex::Ex<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method("catch", std::vec![handler.expr().clone()], handler.refs())
  }
}

impl<'s, T: crate::rust::awaited::Awaited<Value = T>> crate::rust::ex::Ex<'s, Promise<T>> {
  /// `self.then(on_fulfilled)`: `on_fulfilled` runs with the promise's value once it is fulfilled. The handler is
  /// exactly `(value: T) => void` (the owner's ruling "Exact `then`"), so the result is a `Promise<void>`, which `catch`
  /// handles. For a nested promise, `AsyncBlock::await_const` binds the settled value.
  pub fn then(
    &self,
    on_fulfilled: &crate::rust::ex::Ex<'s, crate::rust::fn1::Fn1<T, crate::rust::ts_void::TsVoid>>,
  ) -> std::result::Result<
    crate::rust::ex::Ex<'s, Promise<crate::rust::ts_void::TsVoid>>,
    crate::error::build_error::BuildError,
  > {
    self.call_method(
      crate::domain::ts_module::host_member::PROMISE_THEN,
      std::vec![on_fulfilled.expr().clone()],
      on_fulfilled.refs(),
    )
  }
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for Promise<T> {
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_promise_spells_its_value_type() {
    // Test: `Promise<TsVoid>` spells `Promise<void>`, `Promise<TsNumber>` `Promise<number>` and `Promise<EventTarget>`
    // `Promise<EventTarget>`.
    // Justification: an annotation is always derived, never guessed. A promise is spelled from its value's spelling
    // (the owner's ruling "Spell it"), and every value is spelled (the owner's ruling "Spell all (Recommended)"). A
    // marker that claimed another spelling would print a type TypeScript never checked.
    std::assert_eq!(
      <super::Promise<crate::rust::ts_void::TsVoid> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::promise(
        crate::domain::ts_module::types::TsType::Void
      ))
    );
    std::assert_eq!(
      <super::Promise<crate::rust::ts_number::TsNumber> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::promise(
        crate::domain::ts_module::types::TsType::Number
      ))
    );
    std::assert_eq!(
      <super::Promise<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::promise(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Lib(
            crate::domain::ts_module::lib_class::LibClass::EventTarget,
          ),
        )
      ))
    );
  }

  #[test]
  fn then_hands_its_handler_the_value_and_gives_the_promise_catch_handles()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: `document.exitPictureInPicture()`'s `then` with a `(done: void): void` arrow, then `catch` with the
    // swallow handler, prints the chained call as one statement.
    // Justification: `then` is one member call on the promise whose argument is the arrow it was given, and its
    // result is the `Promise<void>` that `catch` is offered on; a wrong member name or a dropped argument would print
    // a script that compiles and does something else.
    let module = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let exited = b.document().exit_picture_in_picture()?;
        let done = b.void_arrow1::<crate::rust::ts_void::TsVoid, _>("done", |_, _| {
          std::result::Result::Ok(())
        })?;
        let swallow = b.void_arrow(|_| std::result::Result::Ok(()))?;
        b.run(&exited.then(&done)?.catch(&swallow)?)
      },
    )?;
    std::assert_eq!(
      crate::domain::compile_native::compile_native(module.module()).ts(),
      "(function () {\n  document.exitPictureInPicture().then((done: void): void => {}).catch((): void => {});\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_then_handler_that_reads_a_closed_declaration_is_refused() {
    // Test: an arrow built in an `if` body that reads the body's `x`, kept and passed to `then` after the body closed,
    // makes the statement `OutOfScope` naming `x`.
    // Justification: `then` must carry its handler's reads into the call it builds, or a handler could close over a
    // name that no longer exists where the promise settles.
    let built = crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      |b| {
        let yes = b.boolean(true);
        let mut escaped = std::option::Option::None;
        b.if_(&yes, |h| {
          let one = h.number(1.0);
          let x = h.constant("x", &one)?;
          escaped = std::option::Option::Some(h.void_arrow1::<crate::rust::ts_void::TsVoid, _>(
            "done",
            |inner, _done| {
              inner.run(&x)?;
              std::result::Result::Ok(())
            },
          )?);
          std::result::Result::Ok(())
        })?;
        match escaped {
          std::option::Option::Some(handler) => {
            let exited = b.document().exit_picture_in_picture()?;
            b.run(&exited.then(&handler)?)
          }
          std::option::Option::None => std::result::Result::Ok(()),
        }
      },
    );
    std::assert_eq!(
      built,
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from("x"),
      })
    );
  }
}
