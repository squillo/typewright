//! `format_rust`: generated Rust laid out by rustfmt, with the crate's own `.rustfmt.toml`.
//!
//! The files are written under a fresh temporary directory at their paths, rustfmt runs once on `entry` (it follows
//! every `mod` declaration, `cfg`-gated ones included, so one run formats the whole tree), and the files are read
//! back. The edition is the config's own (`edition = "2024"`). The directory is removed whatever happens. A file
//! `entry` does not reach comes back as it went in, and the crate's `cargo fmt --check` then refuses it.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the tests' root is `crate_root::crate_root()`, so under the mutation runner they read the snapshot's `.rustfmt.toml`; no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `files` (path relative to the crate root, text), each as rustfmt lays it out from `entry` under `crate_root`'s
/// `.rustfmt.toml`.
pub fn format_rust(
  crate_root: &std::path::Path,
  entry: &str,
  files: std::vec::Vec<(std::string::String, std::string::String)>,
) -> std::result::Result<
  std::vec::Vec<(std::string::String, std::string::String)>,
  crate::dom_gen_error::DomGenError,
> {
  let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::Format { reason };
  let nanos = std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map(|elapsed| elapsed.as_nanos())
    .unwrap_or_default();
  let directory = std::env::temp_dir().join(std::format!(
    "typewright-dom-gen-{}-{nanos}-{:?}",
    std::process::id(),
    std::thread::current().id()
  ));
  let run = || -> std::result::Result<_, crate::dom_gen_error::DomGenError> {
    for (path, text) in &files {
      let target = directory.join(path);
      if let std::option::Option::Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
          .map_err(|error| refused(std::format!("{}: {error}", parent.display())))?;
      }
      std::fs::write(&target, text)
        .map_err(|error| refused(std::format!("{}: {error}", target.display())))?;
    }
    let output = std::process::Command::new("rustfmt")
      .arg("--config-path")
      .arg(crate_root.join(".rustfmt.toml"))
      .arg(directory.join(entry))
      .output()
      .map_err(|error| refused(std::format!("rustfmt could not be run: {error}")))?;
    if !output.status.success() {
      return std::result::Result::Err(refused(std::format!(
        "rustfmt refused {entry}: {}",
        std::string::String::from_utf8_lossy(&output.stderr)
      )));
    }
    files
      .iter()
      .map(|(path, _)| {
        std::fs::read_to_string(directory.join(path))
          .map(|text| (path.clone(), text))
          .map_err(|error| refused(std::format!("{path}: {error}")))
      })
      .collect()
  };
  let formatted = run();
  let removed = std::fs::remove_dir_all(&directory);
  let formatted = formatted?;
  removed.map_err(|error| refused(std::format!("{}: {error}", directory.display())))?;
  std::result::Result::Ok(formatted)
}

#[cfg(test)]
mod tests {
  fn root() -> std::path::PathBuf {
    crate::crate_root::crate_root()
  }

  #[test]
  fn a_tree_is_laid_out_through_its_gated_modules_and_the_directory_is_removed() {
    // Test: an entry declaring a `cfg`-gated child, and the child holding an over-long impl, both come back as
    // rustfmt lays them out with the crate's two-space indent; a file the entry does not reach comes back as it
    // went in; and nothing named for this process is left in the temporary directory.
    // Justification: the generated markers reach the core only through this, so a child left unformatted would fail
    // `cargo fmt --check`, and a leftover directory per run would fill the disk on the M1's mutation runs.
    let files = std::vec![
      (
        std::string::String::from("src/a.rs"),
        std::string::String::from("#[cfg(feature = \"x\")]\npub mod b;\nfn   f() {}\n"),
      ),
      (
        std::string::String::from("src/a/b.rs"),
        std::string::String::from(
          "impl crate::rust::extends::Extends<crate::rust::dom::credentials_payments::authenticator_response::AuthenticatorResponse> for AuthenticatorAttestationResponse {}\n",
        ),
      ),
      (
        std::string::String::from("src/c.rs"),
        std::string::String::from("fn   g() {}\n"),
      ),
    ];
    std::assert_eq!(
      super::format_rust(&root(), "src/a.rs", files),
      std::result::Result::Ok(std::vec![
        (
          std::string::String::from("src/a.rs"),
          std::string::String::from("#[cfg(feature = \"x\")]\npub mod b;\nfn f() {}\n"),
        ),
        (
          std::string::String::from("src/a/b.rs"),
          std::string::String::from(
            "impl\n  crate::rust::extends::Extends<\n    crate::rust::dom::credentials_payments::authenticator_response::AuthenticatorResponse,\n  > for AuthenticatorAttestationResponse\n{\n}\n",
          ),
        ),
        (
          std::string::String::from("src/c.rs"),
          std::string::String::from("fn   g() {}\n"),
        ),
      ])
    );
    let prefix = std::format!("typewright-dom-gen-{}-", std::process::id());
    let leftover = std::fs::read_dir(std::env::temp_dir())
      .into_iter()
      .flatten()
      .flatten()
      .any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        name.starts_with(&prefix)
          && name.ends_with(&std::format!("{:?}", std::thread::current().id()))
      });
    std::assert!(!leftover);
  }

  #[test]
  fn rust_that_does_not_parse_is_refused() {
    // Test: an entry that is not Rust is `Format`, and its message names the entry.
    // Justification: a renderer bug must stop generation, not check in text the compiler will refuse later.
    match super::format_rust(
      &root(),
      "src/a.rs",
      std::vec![(
        std::string::String::from("src/a.rs"),
        std::string::String::from("fn {\n")
      )],
    ) {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Format { reason }) => {
        std::assert!(reason.starts_with("rustfmt refused src/a.rs: "), "{reason}")
      }
      other => std::panic!("{other:?}"),
    }
  }
}
