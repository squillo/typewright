//! `RuntimePort`: a `chrome.runtime.Port`, made only by `Block::runtime_connect`, and what can be done with it.
//!
//! A message in either direction is JSON data: a handler gets a `JsonValue`, and `post_message` takes a `JsonText`
//! value only. It has no spelling in the model (lib.dom has no `chrome`), so a constant of it is not annotated.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A long-lived connection to another part of the extension.
#[derive(Debug)]
pub enum RuntimePort {}

impl crate::rust::seal::Seal for RuntimePort {}

impl crate::rust::ty::Ty for RuntimePort {
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

impl<'s> crate::rust::ex::Ex<'s, RuntimePort> {
  /// `self.<event>.addListener(handler)`.
  fn listen<F: crate::rust::ty::Ty>(
    &self,
    event: &'static str,
    handler: &crate::rust::ex::Ex<'s, F>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::member(
          self.expr().clone(),
          crate::domain::ts_module::member_name::MemberName::fixed(event),
        ),
        crate::domain::ts_module::member_name::MemberName::fixed(
          crate::domain::ts_module::host_member::ADD_LISTENER,
        ),
        std::vec![handler.expr().clone()],
      ),
      [self.refs(), handler.refs()].concat(),
    )
  }

  /// `self.onMessage.addListener(handler)`: `handler` runs for each message, which it gets as JSON data.
  pub fn on_message(
    &self,
    handler: &crate::rust::ex::Ex<
      's,
      crate::rust::fn1::Fn1<crate::rust::json_value::JsonValue, crate::rust::ts_void::TsVoid>,
    >,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid> {
    self.listen(crate::domain::ts_module::host_member::ON_MESSAGE, handler)
  }

  /// `self.onDisconnect.addListener(handler)`: `handler` runs once, when the other end goes away.
  pub fn on_disconnect(
    &self,
    handler: &crate::rust::ex::Ex<'s, crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid> {
    self.listen(
      crate::domain::ts_module::host_member::ON_DISCONNECT,
      handler,
    )
  }

  /// `self.postMessage(message)`: sends JSON data to the other end.
  pub fn post_message<T: crate::rust::json_text::JsonText>(
    &self,
    message: &crate::rust::ex::Ex<'s, T>,
  ) -> crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::method_call(
        self.expr().clone(),
        crate::domain::ts_module::member_name::MemberName::fixed(
          crate::domain::ts_module::host_member::POST_MESSAGE,
        ),
        std::vec![message.expr().clone()],
      ),
      [self.refs(), message.refs()].concat(),
    )
  }
}
