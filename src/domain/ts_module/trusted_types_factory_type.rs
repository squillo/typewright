//! The structural factory type shared by the HTML and script-URL policies.
//!
//! Revision History
//! - 2026-11-28T21:27:42Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Model the factory for either policy method.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The factory shape shared by policies whose rules each map a string to a string.
pub(crate) fn factory_type(
  policy: crate::domain::ts_module::types::TsType,
) -> crate::domain::ts_module::types::TsType {
  crate::domain::ts_module::types::TsType::ObjectOf(std::vec![
    crate::domain::ts_module::type_member::TypeMember::required(
      crate::domain::ts_module::member_name::MemberName::fixed("createPolicy"),
      crate::domain::ts_module::types::TsType::FunctionOf {
        params: std::vec![
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("name"),
            crate::domain::ts_module::types::TsType::String,
          ),
          (
            crate::domain::js_literal::js_ident::JsIdent::fixed("rules"),
            policy.clone(),
          ),
        ],
        returns: std::boxed::Box::new(policy),
      },
    )
  ])
}
