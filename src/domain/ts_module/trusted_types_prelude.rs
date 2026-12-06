//! `trusted_types_prelude`: the one statement a script holding an HTML sink write begins with.
//!
//! On the owner's rulings "Always" and "Per-script, closure-held" (2026-11-18), every sink write goes through one
//! Trusted Types policy, which each script creates once and never exposes. The statement is
//!
//! ```text
//! const typewright$html = ((policy) => {
//!   return (html) => {
//!     return policy === null ? html : policy.createHTML(html);
//!   };
//! })(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', {
//!   createHTML: (html) => {
//!     return html;
//!   }
//! }));
//! ```
//!
//! (the TypeScript projection adds the annotations), and every sink write in the script prints as
//! `box.innerHTML = typewright$html('<b>x</b>');`. The policy is held only by the closure: no name reaches it.
//! The wrapper's own name is reserved (`trusted_html_wrapper`), so no model code can call it. FEATURE-DETECTED:
//! where the browser has no `trustedTypes` (or Boa), the policy is `null` and the wrapper returns the markup
//! unchanged, so the script runs as it did. The rules hand the markup back as it is, because the markup is
//! already checked: a `TrustedHtml` is a constant with no script start or text the one encoder escaped.
//!
//! CONSUMERS ship the header `require-trusted-types-for 'script'; trusted-types typewright 'allow-duplicates'`:
//! every script creates a policy of the same name, which a browser allows only with `'allow-duplicates'`.
//! LIMIT: a script that declares its own `trustedTypes` at its top shadows the browser's; nothing refuses it.
//!
//! Built from the model's own nodes and printed by the one printer, so the writer's boundary rule and both
//! projections hold for it as for any statement. Its fixed names go through `JsIdent::fixed` and
//! `MemberName::fixed`, which a debug build checks.
//!
//! Revision History
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always", "Per-script,
//!   closure-held" and "Reserve the name"): NEW.
//! - 2026-11-18T20:10:09Z @AI(typewright-v1 TW-11, Trusted Types): one test pinning the prelude in both projections.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types): the policy name is `TrustedTypesHost::POLICY`, the one spelling the harness's enforcing host admits; it prints `typewright` as before, so no pin changed.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): wrap the fixed createHTML entry as a named property.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `const typewright$html = ...;`, the script's Trusted Types wrapper.
pub(crate) fn trusted_types_prelude() -> crate::domain::ts_module::stmt::Stmt {
  let html = || crate::domain::js_literal::js_ident::JsIdent::fixed("html");
  let policy = || crate::domain::js_literal::js_ident::JsIdent::fixed("policy");
  let trusted_types = || {
    crate::domain::ts_module::expr::Expr::ident(
      crate::domain::js_literal::js_ident::JsIdent::fixed("trustedTypes"),
    )
  };
  let returns =
    |value| crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(value));
  let html_param = || {
    std::vec![crate::domain::ts_module::binding::Binding::typed(
      html(),
      crate::domain::ts_module::types::TsType::String,
    )]
  };
  let wrap = crate::domain::ts_module::expr::Expr::arrow(
    html_param(),
    std::option::Option::Some(crate::domain::ts_module::types::TsType::String),
    std::vec![returns(crate::domain::ts_module::expr::Expr::conditional(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        crate::domain::ts_module::expr::Expr::ident(policy()),
        crate::domain::ts_module::expr::Expr::null(),
      ),
      crate::domain::ts_module::expr::Expr::ident(html()),
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::ident(policy()),
        crate::domain::ts_module::member_name::MemberName::fixed("createHTML"),
        std::vec![crate::domain::ts_module::expr::Expr::ident(html())],
      ),
    ))],
  );
  let make = crate::domain::ts_module::expr::Expr::arrow(
    std::vec![crate::domain::ts_module::binding::Binding::typed(
      policy(),
      crate::domain::ts_module::types::TsType::Union(
        std::boxed::Box::new(
          crate::domain::ts_module::trusted_types_policy_type::trusted_types_policy_type(),
        ),
        std::boxed::Box::new(crate::domain::ts_module::types::TsType::Null),
      ),
    )],
    std::option::Option::None,
    std::vec![returns(wrap)],
  );
  let rules = crate::domain::ts_module::expr::Expr::Object(std::vec![
    crate::domain::ts_module::object_property::ObjectProperty::Named(
      crate::domain::ts_module::object_entry::ObjectEntry::checked(
        "createHTML",
        crate::domain::ts_module::expr::Expr::arrow(
          html_param(),
          std::option::Option::Some(crate::domain::ts_module::types::TsType::String),
          std::vec![returns(crate::domain::ts_module::expr::Expr::ident(html()))],
        ),
      )
    )
  ]);
  let created = crate::domain::ts_module::expr::Expr::conditional(
    crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      crate::domain::ts_module::expr::Expr::type_of(trusted_types()),
      crate::domain::ts_module::expr::Expr::string("undefined"),
    ),
    crate::domain::ts_module::expr::Expr::null(),
    crate::domain::ts_module::expr::Expr::method_call(
      trusted_types(),
      crate::domain::ts_module::member_name::MemberName::fixed("createPolicy"),
      std::vec![
        crate::domain::ts_module::expr::Expr::string(
          crate::domain::vectors::host::trusted_types_host::TrustedTypesHost::POLICY
        ),
        rules
      ],
    ),
  );
  crate::domain::ts_module::stmt::Stmt::Const {
    binding: crate::domain::ts_module::binding::Binding::untyped(
      crate::domain::js_literal::js_ident::JsIdent::trusted_html_wrapper(),
    ),
    init: crate::domain::ts_module::expr::Expr::call(make, std::vec![created]),
  }
}

#[cfg(test)]
mod tests {
  /// The prelude printed alone in `projection`.
  fn printed(projection: crate::domain::ts_module::projection::Projection) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    writer.declare_wrapper();
    crate::domain::ts_module::stmt_printer::print_stmt(
      &mut writer,
      &super::trusted_types_prelude(),
      projection,
    );
    writer.finish()
  }

  #[test]
  fn the_prelude_prints_the_closure_held_policy_in_both_projections() {
    // Test: the prelude prints as the module documentation states, the TypeScript adding only the annotations.
    // Justification: the owner's rulings "Always" and "Per-script, closure-held" (2026-11-18): one policy named
    // `typewright`, created once, held by the closure and never by a name; feature-detected, so a browser without
    // Trusted Types (and Boa) gets the markup back unchanged.
    std::assert_eq!(
      printed(crate::domain::ts_module::projection::Projection::JavaScript),
      "const typewright$html = ((policy) => {\n  return (html) => {\n    return policy === null ? html : policy.createHTML(html);\n  };\n})(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html) => {\n  return html;\n} }));"
    );
    std::assert_eq!(
      printed(crate::domain::ts_module::projection::Projection::TypeScript),
      "const typewright$html = ((policy: { createHTML: (html: string) => string } | null) => {\n  return (html: string): string => {\n    return policy === null ? html : policy.createHTML(html);\n  };\n})(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html: string): string => {\n  return html;\n} }));"
    );
  }
}
