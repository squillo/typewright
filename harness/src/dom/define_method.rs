//! `define_method`: a native method on a prototype (non-enumerable, like a built-in's).
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(PRD-875-EXT P1): NEW.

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
