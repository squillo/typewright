//! The structural factory type shared by the HTML and script-URL policies.
//!
//! Revision History
//! - 2026-11-28T21:27:42Z @AI(PRD-875-EXT CRIT-1, on Scott's ruling "we NEVER hardcord a vendor into typewright"): NEW. Model the factory for either policy method.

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
