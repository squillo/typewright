//! `format_rust`: generated Rust laid out by rustfmt, with the crate's own `.rustfmt.toml`.
//!
//! Nothing is written to disk. rustfmt lays out `entry` from its standard input; the laid-out text is read with syn
//! for its `mod` declarations, `cfg`-gated ones included, and each declared module is found among `files` as
//! rustfmt would find it on disk (`name.rs` or `name/mod.rs`, under the declaring file's own stem unless it is a
//! `mod.rs`, `lib.rs` or `main.rs`; an inline `mod name { ... }` is a directory). Those files are laid out next,
//! one level of the tree at a time, each level in parallel. The edition is the config's own (`edition = "2024"`). A
//! file `entry` does not reach comes back as it went in, and the crate's `cargo fmt --check` then refuses it.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the tests' root is `crate_root::crate_root()`, so under the mutation runner they read the snapshot's `.rustfmt.toml`; no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:11:06Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Tracked fixture in place (Recommended)"): nothing is written to disk. rustfmt lays out each file from its standard input; the modules a file declares are found among the files as rustfmt finds them on disk (syn reads the laid-out text), one level at a time, in parallel. The first test keeps every laid-out value and drops its check that no temporary directory is left (there is none), renamed `a_tree_is_laid_out_through_its_gated_modules`; two tests, appended LAST, pin rustfmt's rules for finding a module and refuse a module with no file, a `#[path]` module, and an entry that is not among the files.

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
  let texts: std::collections::BTreeMap<&str, &str> = files
    .iter()
    .map(|(path, text)| (path.as_str(), text.as_str()))
    .collect();
  let formatted = laid_out(
    crate_root,
    &texts,
    std::vec![std::string::String::from(entry)],
    std::collections::BTreeMap::new(),
  )?;
  let laid = |path: &str, text: &str| match formatted.get(path) {
    std::option::Option::Some(laid) => laid.clone(),
    std::option::Option::None => std::string::String::from(text),
  };
  std::result::Result::Ok(
    files
      .iter()
      .map(|(path, text)| (path.clone(), laid(path, text)))
      .collect(),
  )
}

/// A refusal to lay out generated Rust.
fn refused(reason: std::string::String) -> crate::dom_gen_error::DomGenError {
  crate::dom_gen_error::DomGenError::Format { reason }
}

/// Every file reached from `level`, laid out, added to `formatted`: the level is laid out in parallel, and the modules
/// its files declare are the next level.
fn laid_out(
  crate_root: &std::path::Path,
  texts: &std::collections::BTreeMap<&str, &str>,
  level: std::vec::Vec<std::string::String>,
  mut formatted: std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::result::Result<
  std::collections::BTreeMap<std::string::String, std::string::String>,
  crate::dom_gen_error::DomGenError,
> {
  if level.is_empty() {
    return std::result::Result::Ok(formatted);
  }
  let workers = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
  let chunk = level.len().div_ceil(workers);
  let laid: std::vec::Vec<(std::string::String, std::string::String)> =
    std::thread::scope(|scope| {
      let handles: std::vec::Vec<_> = level
        .chunks(chunk)
        .map(|paths| {
          scope.spawn(move || {
            paths
              .iter()
              .map(|path| format_one(crate_root, path, texts).map(|text| (path.clone(), text)))
              .collect::<std::result::Result<std::vec::Vec<_>, _>>()
          })
        })
        .collect();
      handles
        .into_iter()
        .map(|handle| {
          handle.join().unwrap_or_else(|_| {
            std::result::Result::Err(refused(std::string::String::from(
              "a thread laying out generated Rust panicked",
            )))
          })
        })
        .collect::<std::result::Result<std::vec::Vec<_>, _>>()
        .map(|levels| levels.into_iter().flatten().collect())
    })?;
  let mut next = std::vec::Vec::new();
  for (path, text) in laid {
    next.extend(declared_files(&path, &text, texts)?);
    formatted.insert(path, text);
  }
  laid_out(crate_root, texts, next, formatted)
}

/// `path`'s text from `texts`, laid out by rustfmt from its standard input.
fn format_one(
  crate_root: &std::path::Path,
  path: &str,
  texts: &std::collections::BTreeMap<&str, &str>,
) -> std::result::Result<std::string::String, crate::dom_gen_error::DomGenError> {
  let text = texts.get(path).ok_or_else(|| {
    refused(std::format!(
      "rustfmt refused {path}: it is not among the generated files"
    ))
  })?;
  let mut child = std::process::Command::new("rustfmt")
    .arg("--config-path")
    .arg(crate_root.join(".rustfmt.toml"))
    .arg("--emit")
    .arg("stdout")
    .stdin(std::process::Stdio::piped())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped())
    .spawn()
    .map_err(|error| refused(std::format!("rustfmt could not be run: {error}")))?;
  if let std::option::Option::Some(mut input) = child.stdin.take() {
    std::io::Write::write_all(&mut input, text.as_bytes())
      .map_err(|error| refused(std::format!("rustfmt could not be given {path}: {error}")))?;
  }
  let output = child
    .wait_with_output()
    .map_err(|error| refused(std::format!("rustfmt could not be run: {error}")))?;
  if !output.status.success() {
    return std::result::Result::Err(refused(std::format!(
      "rustfmt refused {path}: {}",
      std::string::String::from_utf8_lossy(&output.stderr)
    )));
  }
  std::string::String::from_utf8(output.stdout).map_err(|error| {
    refused(std::format!(
      "rustfmt gave {path} back as not UTF-8: {error}"
    ))
  })
}

/// The files among `texts` that the `mod` declarations of `path` (laid out as `text`) name.
fn declared_files(
  path: &str,
  text: &str,
  texts: &std::collections::BTreeMap<&str, &str>,
) -> std::result::Result<std::vec::Vec<std::string::String>, crate::dom_gen_error::DomGenError> {
  let file = syn::parse_file(text)
    .map_err(|error| refused(std::format!("{path}: syn could not read it: {error}")))?;
  let file_path = std::path::Path::new(path);
  let directory = match file_path.file_name().and_then(|name| name.to_str()) {
    std::option::Option::Some("mod.rs" | "lib.rs" | "main.rs") => file_path
      .parent()
      .unwrap_or(std::path::Path::new(""))
      .to_path_buf(),
    _ => file_path.with_extension(""),
  };
  modules(path, &file.items, &directory, texts, std::vec::Vec::new())
}

/// `found`, then the file of each module `items` declares under `directory`, an inline module's own declarations under
/// its directory.
fn modules(
  path: &str,
  items: &[syn::Item],
  directory: &std::path::Path,
  texts: &std::collections::BTreeMap<&str, &str>,
  mut found: std::vec::Vec<std::string::String>,
) -> std::result::Result<std::vec::Vec<std::string::String>, crate::dom_gen_error::DomGenError> {
  match items {
    [] => std::result::Result::Ok(found),
    [syn::Item::Mod(module), rest @ ..] => {
      let name = syn::ext::IdentExt::unraw(&module.ident).to_string();
      if module
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("path"))
      {
        return std::result::Result::Err(refused(std::format!(
          "{path}: mod {name} has a #[path], which is not followed"
        )));
      }
      let found = match &module.content {
        std::option::Option::Some((_, inner)) => {
          modules(path, inner, &directory.join(&name), texts, found)?
        }
        std::option::Option::None => {
          let file = [
            directory.join(std::format!("{name}.rs")),
            directory.join(&name).join("mod.rs"),
          ]
          .iter()
          .map(|candidate| candidate.to_string_lossy().into_owned())
          .find(|candidate| texts.contains_key(candidate.as_str()))
          .ok_or_else(|| {
            refused(std::format!(
              "{path}: mod {name} has no file among the generated files"
            ))
          })?;
          found.push(file);
          found
        }
      };
      modules(path, rest, directory, texts, found)
    }
    [_, rest @ ..] => modules(path, rest, directory, texts, found),
  }
}

#[cfg(test)]
mod tests {
  fn root() -> std::path::PathBuf {
    crate::crate_root::crate_root()
  }

  fn owned(pairs: &[(&str, &str)]) -> std::vec::Vec<(std::string::String, std::string::String)> {
    pairs
      .iter()
      .map(|(path, text)| {
        (
          std::string::String::from(*path),
          std::string::String::from(*text),
        )
      })
      .collect()
  }

  #[test]
  fn a_tree_is_laid_out_through_its_gated_modules() {
    // Test: an entry declaring a `cfg`-gated `mod b;` with a long line in `b.rs` and a misspaced `fn` in each file:
    // rustfmt lays them out with the crate's two-space indent; and a file the entry does not reach comes back as it
    // went in.
    // Justification: the generated markers reach the core only through this, so a child left unformatted would fail
    // `cargo fmt --check`.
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

  #[test]
  fn a_module_is_found_as_rustfmt_finds_it_on_disk() {
    // Test: from `src/lib.rs`, `mod e;` after a `fn` is `src/e.rs`; from `src/a.rs`, `mod b;` is `src/a/b/mod.rs` when there is no
    // `src/a/b.rs`, `mod r#type;` is `src/a/type.rs`, and `mod c { mod d; }` is `src/a/c/d.rs`; each is laid out, and
    // `src/a/b/x.rs`, which `b` does not declare, is not.
    // Justification: these are rustfmt's own rules for the files a run on disk reaches, so the tree is laid out
    // exactly as one rustfmt run over it would lay it out; a module missed here would be checked in unformatted.
    let files = owned(&[
      ("src/lib.rs", "fn h() {}\npub mod e;\n"),
      ("src/e.rs", "fn   e() {}\n"),
    ]);
    std::assert_eq!(
      super::format_rust(&root(), "src/lib.rs", files),
      std::result::Result::Ok(owned(&[
        ("src/lib.rs", "fn h() {}\npub mod e;\n"),
        ("src/e.rs", "fn e() {}\n"),
      ]))
    );
    let files = owned(&[
      (
        "src/a.rs",
        "pub mod b;\npub mod r#type;\nmod c {\n  pub mod d;\n}\n",
      ),
      ("src/a/b/mod.rs", "fn   b() {}\n"),
      ("src/a/b/x.rs", "fn   x() {}\n"),
      ("src/a/type.rs", "fn   t() {}\n"),
      ("src/a/c/d.rs", "fn   d() {}\n"),
    ]);
    std::assert_eq!(
      super::format_rust(&root(), "src/a.rs", files),
      std::result::Result::Ok(owned(&[
        (
          "src/a.rs",
          "pub mod b;\npub mod r#type;\nmod c {\n  pub mod d;\n}\n"
        ),
        ("src/a/b/mod.rs", "fn b() {}\n"),
        ("src/a/b/x.rs", "fn   x() {}\n"),
        ("src/a/type.rs", "fn t() {}\n"),
        ("src/a/c/d.rs", "fn d() {}\n"),
      ]))
    );
  }

  #[test]
  fn an_unfound_module_or_entry_and_a_path_module_are_refused() {
    // Test: `mod gone;` with neither `src/a/gone.rs` nor `src/a/gone/mod.rs` among the files is `Format` naming the
    // module; so is `#[path = "x.rs"] mod p;`; and an entry that is not among the files is `Format` naming it.
    // Justification: on disk rustfmt refuses a module it cannot find; and a `#[path]` module is a file this does not
    // follow, so it is refused rather than left unformatted in silence.
    for (text, expected) in [
      ("pub mod gone;\n", "src/a.rs: mod gone has no file"),
      (
        "#[path = \"x.rs\"]\nmod p;\n",
        "src/a.rs: mod p has a #[path]",
      ),
    ] {
      match super::format_rust(&root(), "src/a.rs", owned(&[("src/a.rs", text)])) {
        std::result::Result::Err(crate::dom_gen_error::DomGenError::Format { reason }) => {
          std::assert!(reason.starts_with(expected), "{reason}")
        }
        other => std::panic!("{other:?}"),
      }
    }
    match super::format_rust(&root(), "src/z.rs", owned(&[("src/a.rs", "")])) {
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Format { reason }) => {
        std::assert!(
          reason.starts_with("rustfmt refused src/z.rs: it is not among"),
          "{reason}"
        )
      }
      other => std::panic!("{other:?}"),
    }
  }
}
