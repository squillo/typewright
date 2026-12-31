//! `RuntimePort`: a `chrome.runtime.Port`, made only by `Block::runtime_connect`, and what can be done with it.
//!
//! A message in either direction is JSON data: a handler gets a `JsonValue`, and `post_message` takes a `JsonText`
//! value only. lib.dom has no `chrome`, so it is spelled by its qualified name in the ambient `chrome` namespace
//! (`@types/chrome`'s), `chrome.runtime.Port` (`TsType::Qualified`): an arrow can take one as a parameter and a map,
//! array or record can hold one. A port is an object, never `null`, so it is `NonNull`, and a map's `get` of one is
//! guarded by `Block::guard_defined`. Being an object, it is also a `WeakKey`, so a `WeakSet` can hold one.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:53:42Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `ts_type` spells `chrome.runtime.Port` (`TsType::Qualified`), so a port can be an arrow parameter and sit in a map, array or record; `NonNull`, appended last, so a map's `get` of one is guarded; a test, appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`: `chrome.runtime.Port`, whose names a refusal propagates.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `WeakKey`, appended after `Ambient`: a port is an object, so a `WeakSet` can hold one.

/// A long-lived connection to another part of the extension.
#[derive(Debug)]
pub enum RuntimePort {}

impl crate::rust::seal::Seal for RuntimePort {}

impl crate::rust::ty::Ty for RuntimePort {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    let ident = crate::domain::js_literal::js_ident::JsIdent::new;
    let chrome = crate::domain::ts_module::type_name::TypeName::new(ident(
      crate::domain::ts_module::host_member::CHROME,
    )?)?;
    let runtime = ident(crate::domain::ts_module::host_member::RUNTIME)?;
    let port = ident("Port")?;
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Qualified(
        crate::domain::ts_module::qualified_type_name::QualifiedTypeName::new(chrome, runtime)
          .member(port),
      ),
    ))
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

impl crate::rust::non_null::NonNull for RuntimePort {}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for RuntimePort {
  type Reach = crate::rust::everywhere::Everywhere;
}

impl crate::rust::weak_key::WeakKey for RuntimePort {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_port_is_spelled_by_its_qualified_name_in_the_chrome_namespace() {
    // Test: the marker spells the qualified type `chrome.runtime.Port`.
    // Justification: every annotation of a port (a parameter, a map's value type) is derived from here, and
    // `@types/chrome` declares the interface under exactly that path; another path would name no type.
    let ident = |text: &str| crate::domain::js_literal::js_ident::JsIdent::new(text).unwrap();
    let chrome = crate::domain::ts_module::type_name::TypeName::new(ident("chrome")).unwrap();
    std::assert_eq!(
      <super::RuntimePort as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Qualified(
        crate::domain::ts_module::qualified_type_name::QualifiedTypeName::new(
          chrome,
          ident("runtime")
        )
        .member(ident("Port"))
      ))
    );
  }
}
