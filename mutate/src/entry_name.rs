//! `entry_name`: a directory entry's name as text, or a refusal.
//!
//! A path in a hashed tree is recorded as text, and a name that is not valid UTF-8 has no faithful text form: a
//! lossy conversion would make two different files the same entry. Refusing is the fail-closed answer.
//!
//! Revision History
//! - 2026-10-27T23:40:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `name` (an entry of `parent`) as text.
pub fn entry_name(
  name: std::ffi::OsString,
  parent: &std::path::Path,
) -> std::result::Result<std::string::String, crate::mutate_error::MutateError> {
  name
    .into_string()
    .map_err(|raw| crate::mutate_error::MutateError::Refused {
      path: parent.join(&raw).display().to_string(),
      reason: std::string::String::from("the file name is not valid UTF-8"),
    })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_valid_name_comes_back_and_a_name_that_is_not_utf8_is_refused() {
    // Test: `lib.rs` is returned as it is; the single byte 0xFF is `Refused`, naming the parent.
    // Justification: a lossy name would let two files share one entry in a hash that vouches for a whole tree.
    // (The refusal is exercised here with a name built from bytes, because this filesystem will not create one.)
    let parent = std::path::Path::new("/tree");
    std::assert_eq!(
      super::entry_name(std::ffi::OsString::from("lib.rs"), parent),
      std::result::Result::Ok("lib.rs".to_string())
    );
    let bad = <std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(std::vec![0xff]);
    match super::entry_name(bad, parent) {
      std::result::Result::Err(crate::mutate_error::MutateError::Refused { path, reason }) => {
        std::assert!(path.starts_with("/tree"), "{path}");
        std::assert!(reason.contains("UTF-8"), "{reason}");
      }
      other => std::panic!("expected Refused, got {other:?}"),
    }
  }
}
