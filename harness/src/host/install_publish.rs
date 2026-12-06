//! `install_publish`: the global `publish`, the host capability a test script calls to hand a value back.
//!
//! The global is a plain native (`publish`) of two declared arguments, a writable, NON-enumerable,
//! configurable, non-constructible property of the global object, exactly as `fetch` and the timers are.
//! Its name is the core's `PUBLISH_GLOBAL`, one spelling shared with the test helper that prints the call
//! and (when step E, an owned deferral, builds it) with the oracle's emitted-tree scan. It is installed after every other global an empty host
//! has, so every existing global keeps its position in the global object's own-key order (the order is
//! property creation order) and nothing the host binds earlier can depend on it. Only an enforcing host's
//! `trustedTypes` comes after it.
//!
//! TEST HOST ONLY: `publish` is never shipped. A page has no such global, and every executor that runs a
//! printed test script (the real-browser executors included) must realize one of this name.
//!
//! Revision History
//! - 2026-11-08T22:40:49Z @AI(typewright-v1 A2, lane H): NEW.
//! - 2026-11-09T01:52:45Z @AI(typewright-v1 A2 verify M2, applied by the orchestrator): the oracle's emitted-tree scan is step E, an owned deferral and not built; the doc said it already shared the spelling.
//! - 2026-11-09T01:31:28Z @AI(typewright-v1 A2 verify L1, applied by the orchestrator): the test reads the last own string key with `next_back()` (the iterator is double-ended; clippy `double_ended_iterator_last` under `-D warnings`), same value.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types): the doc says `publish` is last among the globals an empty host has; an enforcing host's `trustedTypes` follows it. No code changed.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the global `publish`.
pub fn install_publish(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  context.register_global_builtin_callable(
    boa_engine::JsString::from(typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL),
    2,
    boa_engine::NativeFunction::from_fn_ptr(crate::host::publish::publish),
  )?;
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn publish_is_a_global_function_of_two_declared_arguments() -> boa_engine::JsResult<()> {
    // Test: the global named by `PUBLISH_GLOBAL` is a callable whose `typeof` is `function`, whose `length`
    // is the two declared arguments (a name and a value), and which is not enumerable.
    // Justification: a script calls it as `publish(name, value)`, so it must exist after `install_host`;
    // a declared length other than 2 would misreport the capability's arity (the same pin `fetch` has for
    // its length of 1), and an enumerable global would show up in `Object.keys(globalThis)` where no page has it.
    let mut world = crate::test_world::world();
    let global = world.context.global_object();
    let name = typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL;
    let function = global.get(boa_engine::JsString::from(name), &mut world.context)?;
    std::assert!(function.as_callable().is_some(), "{function:?}");
    std::assert_eq!(function.type_of(), "function");
    let length = function
      .as_object()
      .map(|object| object.get(boa_engine::JsString::from("length"), &mut world.context))
      .transpose()?;
    std::assert_eq!(
      length.and_then(|length| length.as_number()),
      std::option::Option::Some(2.0)
    );
    let enumerable = crate::test_world::enumerable_keys(&global, &mut world.context)?;
    std::assert!(
      !enumerable.iter().any(|key| key == name),
      "`{name}` is enumerable"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn publish_is_the_last_global_the_host_installs() -> boa_engine::JsResult<()> {
    // Test: after `install_dom` and `install_host` in a test world, the last string key among the global
    // object's own property keys is `publish`.
    // Justification: the own-key order of the global is its property creation order, so appending the
    // install last leaves every existing global's relative position unchanged (the LAST-POSITION law);
    // an install placed earlier would put another global after it and move the ones that follow.
    let mut world = crate::test_world::world();
    let keys = world
      .context
      .global_object()
      .own_property_keys(&mut world.context)?;
    let last = keys
      .iter()
      .filter_map(|key| match key {
        boa_engine::property::PropertyKey::String(name) => {
          std::option::Option::Some(name.to_std_string_escaped())
        }
        _ => std::option::Option::None,
      })
      .next_back();
    std::assert_eq!(
      last,
      std::option::Option::Some(std::string::String::from(
        typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL
      ))
    );
    std::result::Result::Ok(())
  }
}
