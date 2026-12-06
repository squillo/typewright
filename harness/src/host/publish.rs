//! `publish(name, value)`: set the global `name` to `value`, so the session can read it back after the run.
//!
//! The host capability a test script calls to hand a value to the harness. The write is the SAME `[[Set]]`
//! a script's `globalThis[name] = value` performs (the receiver is the global object), so a second publish
//! of a name replaces the first, an existing setter in the chain runs, a new name becomes an ordinary data
//! property (writable, enumerable, configurable), and the value passes through by reference, unchanged. The
//! name is checked first (`published_name`: arity, kind, identifier, `__proto__`); the call returns
//! `undefined`, never the value.
//!
//! When the engine REFUSES the write (the global is not writable: `window` and `__typewright_host` are
//! bound read-only), `publish` THROWS the engine's own `TypeError`, `cannot set non-writable property:
//! {name}`. A capability that reported success for a write it did not make is the failure the harness's
//! "every refusal is typed, never a pass" contract exists to prevent. `publish` records NO `HostEffect`
//! and NO refusal: the registry's effect and refusal lists are the outcome of what the page did, and a
//! published value is the harness's own read-back channel, not a page effect.
//!
//! Revision History
//! - 2026-11-08T22:40:32Z @AI(typewright-v1 A2, lane H): NEW.
//! - 2026-11-09T15:47:49Z @AI(typewright-v1 /loop X3 pre-check): rustfmt reflow only (`cargo fmt` on the pinned stable 1.98.1, as verify.sh step 1 checks it); no token, string literal or expected value changed.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `publish`.
pub fn publish(
  _this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let name = crate::host::published_name::published_name(arguments, context)?;
  context.global_object().set(
    boa_engine::JsString::from(name.as_str()),
    arguments.get(1).cloned().unwrap_or_default(),
    true,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}

#[cfg(test)]
mod tests {
  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  #[test]
  fn the_value_and_the_name_published_are_the_ones_passed() -> boa_engine::JsResult<()> {
    // Test: three publishes under three different names (a number, a string and an object) leave each
    // name holding its own value, and the object keeps its identity.
    // Justification: a publish that wrote a fixed name, or a fixed value, or a copy of an object would
    // still publish "something"; two distinct names and values in one session, and an `equals` on the
    // object, are what tell the passed name and the passed value apart from any constant.
    let mut world = crate::test_world::world();
    let object = boa_engine::JsObject::with_null_proto();
    let this = boa_engine::JsValue::undefined();
    super::publish(
      &this,
      &[string("first"), boa_engine::JsValue::from(7)],
      &mut world.context,
    )?;
    super::publish(
      &this,
      &[string("second"), string("two")],
      &mut world.context,
    )?;
    super::publish(
      &this,
      &[string("third"), boa_engine::JsValue::from(object.clone())],
      &mut world.context,
    )?;
    let global = world.context.global_object();
    let first = global.get(boa_engine::JsString::from("first"), &mut world.context)?;
    std::assert_eq!(first.as_number(), std::option::Option::Some(7.0));
    let second = global
      .get(boa_engine::JsString::from("second"), &mut world.context)?
      .to_string(&mut world.context)?
      .to_std_string_escaped();
    std::assert_eq!(second, "two");
    let third = global.get(boa_engine::JsString::from("third"), &mut world.context)?;
    std::assert!(
      third
        .as_object()
        .is_some_and(|found| boa_engine::JsObject::equals(&found, &object)),
      "{third:?}"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn publish_returns_undefined() -> boa_engine::JsResult<()> {
    // Test: a successful publish of a number, `null` and a string each returns `undefined`.
    // Justification: the call is an expression statement in every printed script, so its value is never
    // read by a script today; returning the value or a boolean would be a second, unpinned contract that
    // a real-browser executor would have to match, so the answer is fixed at `undefined`.
    let mut world = crate::test_world::world();
    for value in [
      boa_engine::JsValue::from(5),
      boa_engine::JsValue::null(),
      string("s"),
    ] {
      let answer = super::publish(
        &boa_engine::JsValue::undefined(),
        &[string("x"), value],
        &mut world.context,
      )?;
      std::assert!(answer.is_undefined(), "{answer:?}");
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_write_to_a_non_writable_global_throws_a_type_error() -> boa_engine::JsResult<()> {
    // Test: publishing onto `window` (bound read-only by the DOM host) and onto a global this test
    // defines as non-writable is a `TypeError` carrying the engine's own message, and the old value stays.
    // Justification: a write the engine refuses must not look like a success (the harness's contract is
    // that every refusal is typed, never a pass), and the value that was there must still be there.
    let mut world = crate::test_world::world();
    let global = world.context.global_object();
    global.define_property_or_throw(
      boa_engine::JsString::from("locked"),
      boa_engine::property::PropertyDescriptor::builder()
        .value(1)
        .writable(false)
        .enumerable(false)
        .configurable(false),
      &mut world.context,
    )?;
    for name in ["window", "locked"] {
      let (kind, message) = crate::test_world::refusal(
        super::publish(
          &boa_engine::JsValue::undefined(),
          &[string(name), boa_engine::JsValue::from(2)],
          &mut world.context,
        ),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError", "{name}");
      std::assert_eq!(
        message,
        std::format!("cannot set non-writable property: {name}")
      );
    }
    let locked = global.get(boa_engine::JsString::from("locked"), &mut world.context)?;
    std::assert_eq!(locked.as_number(), std::option::Option::Some(1.0));
    let window = global.get(boa_engine::JsString::from("window"), &mut world.context)?;
    std::assert!(
      window
        .as_object()
        .is_some_and(|found| boa_engine::JsObject::equals(&found, &global)),
      "{window:?}"
    );
    std::result::Result::Ok(())
  }
}
