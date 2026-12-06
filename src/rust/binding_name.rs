//! Names accepted by typed declarations. Plain text uses the ASCII check.
//!
//! Revision History
//! - 2026-11-28T22:21:01Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A typed binding accepts ordinary text or an explicitly checked Unicode name.
pub trait BindingName {
  /// The caller's spelling for diagnostics.
  fn text(&self) -> &str;

  /// The validated name stored in the scope and emitted in the program.
  fn checked(
    &self,
  ) -> std::result::Result<
    crate::domain::js_literal::name::Name,
    crate::error::ident_error::IdentError,
  > {
    crate::domain::js_literal::js_ident::JsIdent::new(self.text()).map(Into::into)
  }
}

impl<T: AsRef<str> + ?Sized> BindingName for T {
  fn text(&self) -> &str {
    self.as_ref()
  }
}

impl BindingName for crate::domain::js_literal::unicode_ident::UnicodeIdent {
  fn text(&self) -> &str {
    self.as_str()
  }

  fn checked(
    &self,
  ) -> std::result::Result<
    crate::domain::js_literal::name::Name,
    crate::error::ident_error::IdentError,
  > {
    Ok(self.clone().into())
  }
}

impl BindingName for crate::domain::js_literal::name::Name {
  fn text(&self) -> &str {
    self.as_str()
  }

  fn checked(
    &self,
  ) -> std::result::Result<
    crate::domain::js_literal::name::Name,
    crate::error::ident_error::IdentError,
  > {
    Ok(self.clone())
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_binding_uses_the_selected_identifier_check() {
    // Test: compare diagnostic text and validation for raw and explicitly checked Unicode spellings.
    // Justification: a checked name is accepted unchanged and a raw name keeps its ASCII refusal.
    type Unicode = crate::domain::js_literal::unicode_ident::UnicodeIdent;
    let checked = Unicode::new("π").unwrap();
    let name: crate::domain::js_literal::name::Name = checked.clone().into();
    std::assert_eq!(super::BindingName::text(&checked), "π");
    std::assert_eq!(super::BindingName::text(&name), "π");
    std::assert_eq!(super::BindingName::checked(&name), Ok(name.clone()));
    std::assert_eq!(super::BindingName::checked(&checked), Ok(name));
    std::assert_eq!(
      super::BindingName::checked("π").unwrap_err(),
      crate::domain::js_literal::js_ident::JsIdent::new("π").unwrap_err()
    );
  }
}
