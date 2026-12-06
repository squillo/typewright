//! `checkout_temp_dir`: the folder in the system temp dir that holds this checkout's unit-test scratch.
//!
//! A unit test names its scratch path and clears it before use. Directly under the system temp dir, the same test run
//! from a second checkout on the same machine clears the first one's scratch while it is in use: the release gate's
//! tree and a verify tree in one VM did so on 2026-12-01 (`rustc` lost its working directory, and a `.gate/run.lock`
//! was left behind). The folder is named for a hash of the crate's manifest directory, so each checkout (and each
//! lane's snapshot) has its own, and keeps it from run to run, clearing its own leftovers as before.
//!
//! Revision History
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// This checkout's folder in the system temp dir, made if it is missing.
pub(crate) fn checkout_temp_dir() -> std::path::PathBuf {
  let mut hasher = std::hash::DefaultHasher::new();
  std::hash::Hash::hash(env!("CARGO_MANIFEST_DIR"), &mut hasher);
  let folder = std::env::temp_dir().join(std::format!(
    "typewright-tests-{:016x}",
    std::hash::Hasher::finish(&hasher)
  ));
  std::assert!(
    std::fs::create_dir_all(&folder).is_ok(),
    "{} cannot be made",
    folder.display()
  );
  folder
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_folder_is_made_in_the_system_temp_dir_named_for_this_checkout_and_kept_between_calls() {
    // Test: the folder exists, its parent is the system temp dir, its name is `typewright-tests-` and sixteen
    // lower-case hex digits, and a second call answers the same path.
    // Justification: a folder inside the checkout would let `git` find the enclosing repository from a test's
    // scratch, and a folder that moved between calls would split one test's scratch in two.
    let folder = super::checkout_temp_dir();
    std::assert!(folder.is_dir(), "{}", folder.display());
    std::assert_eq!(
      folder.parent(),
      std::option::Option::Some(std::env::temp_dir().as_path())
    );
    let name = folder
      .file_name()
      .and_then(|name| name.to_str())
      .unwrap_or_default();
    let digits = name.strip_prefix("typewright-tests-").unwrap_or_default();
    std::assert!(
      digits.len() == 16
        && digits
          .bytes()
          .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
      "{name}"
    );
    std::assert_eq!(super::checkout_temp_dir(), folder);
  }
}
