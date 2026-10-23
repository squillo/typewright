//! `illegal_constructor`: what `new Element()` and its siblings do in a browser: throw.
//!
//! The interfaces exist so `x instanceof Element` is meaningful; a script cannot make a node with them.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.

/// The native body of every interface constructor.
pub fn illegal_constructor(
  _this: &boa_engine::JsValue,
  _arguments: &[boa_engine::JsValue],
  _context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  std::result::Result::Err(boa_engine::JsError::from(
    boa_engine::JsNativeError::typ().with_message("Illegal constructor"),
  ))
}
