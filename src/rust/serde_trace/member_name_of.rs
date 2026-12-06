//! `member_name_of`: a serde field name or variant tag as the key TypeScript writes it under.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `text`, the serde name of a field or of a variant's tag, as a `MemberName` (the one check every hand-built
/// declaration goes through), or `Name` with that check's refusal.
pub(crate) fn member_name_of(
  text: &str,
) -> std::result::Result<
  crate::domain::ts_module::member_name::MemberName,
  crate::error::serde_trace_error::SerdeTraceError,
> {
  crate::domain::ts_module::member_name::MemberName::new(text).map_err(|refusal| {
    crate::error::serde_trace_error::SerdeTraceError::Name {
      name: std::string::String::from(text),
      refusal,
    }
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_serde_name_is_the_key_or_is_refused_with_its_text() {
    // Test: `type` is kept (a reserved word is a property name); `first-name` is refused, naming `first-name`.
    // Justification: `#[serde(rename_all = "kebab-case")]` gives keys the model cannot write bare, and the reader
    // must see which one.
    std::assert_eq!(
      super::member_name_of("type").map(|name| std::string::String::from(name.as_str())),
      std::result::Result::Ok(std::string::String::from("type"))
    );
    std::assert_eq!(
      super::member_name_of("first-name"),
      std::result::Result::Err(crate::error::serde_trace_error::SerdeTraceError::Name {
        name: std::string::String::from("first-name"),
        refusal: crate::domain::ts_module::member_name::MemberName::new("first-name").unwrap_err(),
      })
    );
  }
}
