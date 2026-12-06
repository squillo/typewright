//! `define_method`: a native method on a prototype (non-enumerable, like a built-in's).
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Defines `name` on `target` as the native `function`.
pub fn define_method(
  target: &boa_engine::JsObject,
  name: &str,
  function: boa_engine::native_function::NativeFunctionPointer,
  length: usize,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let built = boa_engine::object::FunctionObjectBuilder::new(
    context.realm(),
    boa_engine::NativeFunction::from_fn_ptr(function),
  )
  .name(boa_engine::JsString::from(name))
  .length(length)
  .constructor(false)
  .build();
  target
    .define_property_or_throw(
      boa_engine::JsString::from(name),
      boa_engine::property::PropertyDescriptor::builder()
        .value(built)
        .writable(true)
        .enumerable(false)
        .configurable(true),
      context,
    )
    .map(|_| ())
}
