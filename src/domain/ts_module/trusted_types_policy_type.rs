//! The TypeScript type the printer gives a Trusted Types policy: `{ createHTML: (html: string) => string }`.
//!
//! The pinned TypeScript (6.0.3) declares no Trusted Types: no `trustedTypes`, no `TrustedHTML`, and `innerHTML`
//! is a plain `string`. On Scott's ruling "One ambient declaration" (2026-11-18) the printed TypeScript declares
//! what it uses, and this is that type. `createHTML` is typed as returning `string`: the ONE stated place where
//! the printed types differ from run time, because a real policy returns a `TrustedHTML`, which every HTML sink
//! accepts and which stringifies to the same markup. The same shape types the rules object handed to
//! `createPolicy` (`trusted_types_declaration_printer`) and the policy the prelude holds
//! (`trusted_types_prelude`).
//!
//! Revision History
//! - 2026-11-18T19:46:00Z @AI(PRD-875-EXT TW-11, Trusted Types, on Scott's ruling "One ambient declaration"): NEW.
//! - 2026-11-18T20:10:09Z @AI(PRD-875-EXT TW-11, Trusted Types): one test pinning the printed type.
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

/// `{ createHTML: (html: string) => string }`.
pub(crate) fn trusted_types_policy_type() -> crate::domain::ts_module::types::TsType {
  crate::domain::ts_module::types::TsType::ObjectOf(std::vec![
    crate::domain::ts_module::type_member::TypeMember::required(
      crate::domain::ts_module::member_name::MemberName::fixed("createHTML"),
      crate::domain::ts_module::types::TsType::FunctionOf {
        params: std::vec![(
          crate::domain::js_literal::js_ident::JsIdent::fixed("html"),
          crate::domain::ts_module::types::TsType::String,
        )],
        returns: std::boxed::Box::new(crate::domain::ts_module::types::TsType::String),
      },
    )
  ])
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_policy_type_prints_as_an_object_whose_create_html_maps_a_string_to_a_string() {
    // Test: the type prints as `{ createHTML: (html: string) => string }`.
    // Justification: the book states this shape as the one place where the printed types differ from run time;
    // the declaration and the prelude both print it, so a change here changes every script that writes a sink.
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    crate::domain::ts_module::type_printer::print_type(
      &mut writer,
      &super::trusted_types_policy_type(),
    );
    std::assert_eq!(writer.finish(), "{ createHTML: (html: string) => string }");
  }
}
