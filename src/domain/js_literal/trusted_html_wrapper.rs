//! The name of the Trusted Types wrapper the printer writes, reserved so no model code can spell it.
//!
//! Every HTML sink write goes through one Trusted Types policy (the owner's ruling "Always", 2026-11-18): a script
//! that holds a sink write prints `const typewright$html = ...` once at its top, and each write prints as
//! `box.innerHTML = typewright$html(markup);`. The wrapper turns any string it is given into trusted HTML, so
//! code that could call it could reach the other Trusted Types sinks with a string of its choosing. On the owner's
//! ruling "Reserve the name" (2026-11-18) both identifier checks (`JsIdent`, `UnicodeIdent`) refuse this name
//! (`IdentError::GeneratorName`): no binding, read, path or import can spell it. The printer builds it through
//! `JsIdent::trusted_html_wrapper`, which is crate-private, and no public function returns a model value that
//! holds it. A member `.typewright$html` is a property, not this binding, and is accepted.
//!
//! Revision History
//! - 2026-11-18T19:20:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Reserve the name"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The wrapper's name.
pub const TRUSTED_HTML_WRAPPER: &str = "typewright$html";

#[cfg(test)]
mod tests {
  #[test]
  fn the_wrapper_name_is_refused_only_for_being_the_generators() {
    // Test: the name is `typewright$html`, and each identifier check refuses it as `GeneratorName`, not for its
    // shape or as a reserved word, so it is a well-formed identifier taken out of the model's reach on purpose; a
    // member name accepts it.
    // Justification: a name that some other rule already refused would read as covered while telling a caller
    // the wrong reason; and a change of the name must move the refusal with it.
    std::assert_eq!(super::TRUSTED_HTML_WRAPPER, "typewright$html");
    let refusal = std::option::Option::Some(crate::error::ident_error::IdentError::GeneratorName {
      ident: std::string::String::from(super::TRUSTED_HTML_WRAPPER),
    });
    std::assert_eq!(
      crate::domain::js_literal::js_ident::JsIdent::new(super::TRUSTED_HTML_WRAPPER).err(),
      refusal
    );
    std::assert_eq!(
      crate::domain::js_literal::unicode_ident::UnicodeIdent::new(super::TRUSTED_HTML_WRAPPER)
        .err(),
      refusal
    );
    // A member of that name is a property, not the wrapper's binding, so a member name may spell it.
    std::assert_eq!(
      crate::domain::ts_module::member_name::MemberName::new(super::TRUSTED_HTML_WRAPPER)
        .map(|member| std::string::String::from(member.as_str())),
      std::result::Result::Ok(std::string::String::from("typewright$html"))
    );
  }
}
