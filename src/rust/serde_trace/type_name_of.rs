//! `type_name_of`: a Rust type's serde name as the name of its TypeScript declaration.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `text`, the serde name of a struct or an enum, as a `TypeName`: refused with `Name` when it is not an
/// identifier, and with `Print` when another type already spells it (`Event`, `Record`, `string`).
pub(crate) fn type_name_of(
  text: &str,
) -> std::result::Result<
  crate::domain::ts_module::type_name::TypeName,
  crate::error::serde_trace_error::SerdeTraceError,
> {
  let ident = crate::domain::js_literal::js_ident::JsIdent::new(text).map_err(|refusal| {
    crate::error::serde_trace_error::SerdeTraceError::Name {
      name: std::string::String::from(text),
      refusal,
    }
  })?;
  std::result::Result::Ok(crate::domain::ts_module::type_name::TypeName::new(ident)?)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_serde_name_is_the_declaration_name_or_is_refused() {
    // Test: `Run` is kept; `r-1` is refused as a name, `Event` as a name another type spells.
    // Justification: `#[serde(rename = "…")]` may give a container any text, and a DOM interface's name would print
    // a declaration that shadows the DOM type the model spells itself.
    std::assert_eq!(
      super::type_name_of("Run").map(|name| std::string::String::from(name.ident().as_str())),
      std::result::Result::Ok(std::string::String::from("Run"))
    );
    std::assert!(std::matches!(
      super::type_name_of("r-1"),
      std::result::Result::Err(crate::error::serde_trace_error::SerdeTraceError::Name { .. })
    ));
    std::assert!(std::matches!(
      super::type_name_of("Event"),
      std::result::Result::Err(crate::error::serde_trace_error::SerdeTraceError::Print(
        crate::error::print_error::PrintError::ReservedTypeName { .. }
      ))
    ));
  }
}
