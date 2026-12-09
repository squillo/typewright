//! `TsBindings`: where a printed program imports ts-rs's declarations from, as a checked module specifier.
//!
//! ts-rs writes one file per type, at an output path relative to its export directory (`Page.ts`, or
//! `sub/Item.ts` under `#[ts(export_to = "sub/")]`). A program imports a type from the specifier of its bindings
//! root and that path, less `.ts`: `import type { Page } from './bindings/Page';`. The root is the program's view
//! of the export directory, so it is configured, and it is checked here, once, before anything is printed.
//!
//! The rules, each a refusal (`TsRsError::Bindings`), never a repair: a specifier is either relative (`.` alone, or
//! starting `./`) or bare (a package path such as `@app/bindings`); its segments are separated by `/`, none is
//! empty (no leading, doubled or trailing `/`), none is `..` (no escape from where the program says the bindings
//! are), and none but a leading one is `.`; every character is an ASCII letter or digit, `-`, `_`, `.` or `@`
//! (so no URL scheme, query, fragment, percent escape, backslash, quote or whitespace). The specifier built for a
//! type is checked by the same rules, so an output path ts-rs was told to write outside its directory
//! (`export_to = "../x/"`) is refused too; ts-rs's import extension (`TS_RS_IMPORT_EXTENSION`, such as `js`) is
//! appended when ts-rs uses one, so the program imports as the bindings import each other.
//!
//! Revision History
//! - 2026-12-09T03:27:05Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): NEW.

/// A checked bindings root: the module specifier a program imports ts-rs's files under.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TsBindings {
  /// The root, checked.
  root: std::string::String,
}

impl TsBindings {
  /// The bindings root `root`, refused unless it is a plain module specifier (see the module documentation).
  ///
  /// ```
  /// let bindings = typewright::domain::data_model::ts_bindings::TsBindings::new("./bindings")?;
  /// std::assert_eq!(bindings.specifier("sub/Item.ts", std::option::Option::None)?, "./bindings/sub/Item");
  /// std::assert!(typewright::domain::data_model::ts_bindings::TsBindings::new("../bindings").is_err());
  /// # std::result::Result::Ok::<(), typewright::error::ts_rs_error::TsRsError>(())
  /// ```
  pub fn new(root: &str) -> std::result::Result<TsBindings, crate::error::ts_rs_error::TsRsError> {
    TsBindings::check(root)?;
    std::result::Result::Ok(TsBindings {
      root: std::string::String::from(root),
    })
  }

  /// The root, as given.
  pub fn as_str(&self) -> &str {
    &self.root
  }

  /// The specifier a program imports the type ts-rs writes at `output_path` from (`/`-separated, ending `.ts`),
  /// with `extension` appended when ts-rs's bindings import each other with one; refused by the same rules.
  pub fn specifier(
    &self,
    output_path: &str,
    extension: std::option::Option<&str>,
  ) -> std::result::Result<std::string::String, crate::error::ts_rs_error::TsRsError> {
    let refused = |reason: &'static str| crate::error::ts_rs_error::TsRsError::Bindings {
      path: std::string::String::from(output_path),
      reason,
    };
    let stem = output_path
      .strip_suffix(".ts")
      .ok_or_else(|| refused("a ts-rs output path ends with `.ts`"))?;
    let mut specifier = std::format!("{}/{stem}", self.root);
    if let std::option::Option::Some(extension) = extension {
      if extension.is_empty() || !extension.chars().all(|c| c.is_ascii_alphanumeric()) {
        return std::result::Result::Err(refused(
          "an import extension is ASCII letters and digits",
        ));
      }
      specifier.push('.');
      specifier.push_str(extension);
    }
    TsBindings::check(&specifier)?;
    std::result::Result::Ok(specifier)
  }

  /// Refuses `path` unless it is a plain module specifier.
  fn check(path: &str) -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    let refused = |reason: &'static str| {
      std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Bindings {
        path: std::string::String::from(path),
        reason,
      })
    };
    if path.is_empty() {
      return refused("it is empty");
    }
    if !path
      .chars()
      .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '@' | '/'))
    {
      return refused("a character outside ASCII letters, digits, `-`, `_`, `.`, `@` and `/`");
    }
    for (index, segment) in path.split('/').enumerate() {
      if segment.is_empty() {
        return refused("an empty segment (a leading, doubled or trailing `/`)");
      }
      if segment == ".." {
        return refused("a `..` segment escapes the bindings");
      }
      if segment == "." && index > 0 {
        return refused("a `.` segment other than the leading one");
      }
    }
    std::result::Result::Ok(())
  }
}

#[cfg(test)]
mod tests {
  type Bindings = super::TsBindings;

  /// The reason `path` is refused as a root, or `ok`.
  fn verdict(path: &str) -> &'static str {
    match Bindings::new(path) {
      std::result::Result::Ok(_) => "ok",
      std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Bindings {
        reason, ..
      }) => reason,
      std::result::Result::Err(_) => "another refusal",
    }
  }

  #[test]
  fn a_relative_or_bare_specifier_is_a_root() {
    // Test: `.`, `./bindings`, `./a/b`, `bindings`, `@app/bindings` and `a-b_c.d` are roots, and `as_str` gives
    // each back unchanged.
    // Justification: these are the specifiers a program can import a ts-rs file by, relative to itself or through
    // a package; refusing one would make a valid layout unusable.
    for path in [
      ".",
      "./bindings",
      "./a/b",
      "bindings",
      "@app/bindings",
      "a-b_c.d",
    ] {
      std::assert_eq!(verdict(path), "ok", "{path}");
      std::assert_eq!(
        Bindings::new(path).map(|b| std::string::String::from(b.as_str())),
        std::result::Result::Ok(std::string::String::from(path))
      );
    }
  }

  #[test]
  fn every_rule_refuses_its_breach() {
    // Test: each rule refuses its own breach with its own reason: empty, an outside character (a scheme colon, a
    // backslash, a space, a query, a quote), an empty segment (leading, doubled, trailing `/`), a `..` anywhere,
    // and a `.` that is not the leading segment.
    // Justification: the owner's ruling: the path is validated, with no `..` escape, and is a valid module
    // specifier. A rule that let its breach through would print an import that leaves the bindings or does not
    // resolve.
    let outside = "a character outside ASCII letters, digits, `-`, `_`, `.`, `@` and `/`";
    let empty = "an empty segment (a leading, doubled or trailing `/`)";
    let cases = [
      ("", "it is empty"),
      ("https://x/b", outside),
      ("a\\b", outside),
      ("a b", outside),
      ("a?b", outside),
      ("a'b", outside),
      ("/bindings", empty),
      ("./a//b", empty),
      ("./bindings/", empty),
      ("../bindings", "a `..` segment escapes the bindings"),
      ("./a/../b", "a `..` segment escapes the bindings"),
      ("..", "a `..` segment escapes the bindings"),
      ("./a/./b", "a `.` segment other than the leading one"),
      ("a/.", "a `.` segment other than the leading one"),
    ];
    for (path, reason) in cases {
      std::assert_eq!(verdict(path), reason, "{path:?}");
    }
  }

  #[test]
  fn a_type_is_imported_from_its_output_path_under_the_root()
  -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    // Test: `Page.ts` under `./bindings` is `./bindings/Page`; `sub/Item.ts` is `./bindings/sub/Item`; with the
    // import extension `js` it is `./bindings/Page.js`; under the root `.` it is `./Page`.
    // Justification: ts-rs writes each type at its output path under the export directory, and its own files
    // import each other with the configured extension; the program must name the same file the same way.
    let bindings = Bindings::new("./bindings")?;
    std::assert_eq!(
      bindings.specifier("Page.ts", std::option::Option::None)?,
      "./bindings/Page"
    );
    std::assert_eq!(
      bindings.specifier("sub/Item.ts", std::option::Option::None)?,
      "./bindings/sub/Item"
    );
    std::assert_eq!(
      bindings.specifier("Page.ts", std::option::Option::Some("js"))?,
      "./bindings/Page.js"
    );
    std::assert_eq!(
      Bindings::new(".")?.specifier("Page.ts", std::option::Option::None)?,
      "./Page"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_output_path_that_leaves_the_root_or_is_not_a_ts_file_is_refused()
  -> std::result::Result<(), crate::error::ts_rs_error::TsRsError> {
    // Test: an output path with a `..` segment, a doubled `/`, no `.ts` ending, a bare `.ts`, or an extension that is
    // empty or not letters and digits is refused, and the refusal names the output path or the specifier.
    // Justification: `#[ts(export_to = "../x/")]` would make the program import a file outside its bindings; the
    // specifier is checked whole, by the root's rules, so no part of it can escape.
    let bindings = Bindings::new("./bindings")?;
    let reason = |path: &str, extension: std::option::Option<&str>| match bindings
      .specifier(path, extension)
    {
      std::result::Result::Ok(specifier) => specifier,
      std::result::Result::Err(crate::error::ts_rs_error::TsRsError::Bindings { path, reason }) => {
        std::format!("{path} {reason}")
      }
      std::result::Result::Err(other) => other.to_string(),
    };
    std::assert_eq!(
      reason("../Page.ts", std::option::Option::None),
      "./bindings/../Page a `..` segment escapes the bindings"
    );
    std::assert_eq!(
      reason("sub//Page.ts", std::option::Option::None),
      "./bindings/sub//Page an empty segment (a leading, doubled or trailing `/`)"
    );
    std::assert_eq!(
      reason("Page.d.ts.txt", std::option::Option::None),
      "Page.d.ts.txt a ts-rs output path ends with `.ts`"
    );
    std::assert_eq!(
      reason(".ts", std::option::Option::None),
      "./bindings/ an empty segment (a leading, doubled or trailing `/`)"
    );
    std::assert_eq!(
      reason("Page.ts", std::option::Option::Some("")),
      "Page.ts an import extension is ASCII letters and digits"
    );
    std::assert_eq!(
      reason("Page.ts", std::option::Option::Some("j/s")),
      "Page.ts an import extension is ASCII letters and digits"
    );
    std::result::Result::Ok(())
  }
}
