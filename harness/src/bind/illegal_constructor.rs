//! `illegal_constructor`: what `new Element()` and its siblings do in a browser: throw.
//!
//! The interfaces exist so `x instanceof Element` is meaningful; a script cannot make a node with them.
//!
//! Revision History
//! - 2026-10-23T15:37:43Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(PRD-875-EXT TW-10 E4, the neutral binding toolkit): moved here from `dom/` unchanged, into `crate::bind`: the DOM and the host state both bind with it, so the host binds into a world with no DOM without naming the DOM's module.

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
