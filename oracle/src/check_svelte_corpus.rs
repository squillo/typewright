//! `check_svelte_corpus`: the oracle's reading of every printed Svelte component in a corpus directory, strictly.
//!
//! The generator writes each component it checks as three files beside the program pairs: `<name>.ts.svelte` (the
//! TypeScript projection), `<name>.js.svelte` (the JavaScript one) and `<name>.svelte-digest`, its digest of the
//! MODEL both were printed from (`ts <digest>` then `js <digest>`, as a pair's `.digest`). For each component:
//!
//! 1. each projection, read by `read_component` (html5ever and oxc, NOT Svelte's parser), digests to the model's
//!    digest of that projection (`OracleError::DigestMismatch` when not);
//! 2. the two instance scripts are the same program with only its types erased (`check_instance_script`: as a
//!    module, with the strip's own `export {};` marker folded when the TypeScript writes no export), and a
//!    component has a script in both projections or in neither;
//! 3. a module script is in the TypeScript projection only, and erases to nothing (`check_pair` against the empty
//!    JavaScript): it holds types alone (the Trusted Types declaration, on the owner's ruling "Module script, declare
//!    var", 2026-11-18);
//! 4. no script element's text, in either projection, holds a raw HTML script-data hazard or line separator
//!    (`check_raw_text`): the reading and the digest see a script's cooked values, not how they were spelled. The
//!    rest of the file is not scanned: its `<script>` tags are the printer's own, and its markup is not script data.
//!
//! Refused, by name: a directory with no component (a check over none checks nothing), a `.svelte` that is not
//! `<name>.ts.svelte` or `<name>.js.svelte`, a projection with no digest beside it, and a digest missing either
//! projection.
//!
//! Revision History
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): NEW.
//! - 2026-11-18T19:50:22Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Module script, declare var"): check 3: a module script is in the TypeScript projection only and erases to nothing.
//! - 2026-11-19T23:35:00Z @AI(typewright-v1, Svelte imports, on the owner's ruling "Typed imports field"): the instance scripts are compared by `check_instance_script` (as Svelte reads them), not `check_pair`: a component whose only import is a type import erased to `export {};` against its correct empty JavaScript.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1, the security landing, on the owner's ruling "One reductive landing first"): check 4: each script element's text (the instance scripts and the module script) is scanned for a raw script-data hazard or line separator (`check_raw_text`), after the other checks; one test.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): the tests' scratch is under `checkout_temp_dir`, this checkout's folder in the system temp dir.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-31T04:13:23Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): `check_svelte_corpus` takes the corpus as data (each file's full path to its text, as `check_corpus` does) and reads nothing from disk, and its tests build that map in memory instead of writing a directory.

/// The number of components checked under `directory` among `files` (each corpus file's full path to its text, as
/// `read_corpus` reads them), when every one agrees with its model.
pub fn check_svelte_corpus(
  directory: &std::path::Path,
  files: &std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
) -> std::result::Result<usize, crate::oracle_error::OracleError> {
  let listing = crate::corpus::list(directory, files)?;
  if listing.component_digests.is_empty() {
    return std::result::Result::Err(refuse(
      directory,
      "no Svelte component (`<name>.svelte-digest`): a check over none checks nothing",
    ));
  }
  for path in &listing.components {
    let stem = path
      .file_name()
      .and_then(|name| name.to_str())
      .and_then(|name| {
        name
          .strip_suffix(".ts.svelte")
          .or_else(|| name.strip_suffix(".js.svelte"))
      })
      .ok_or_else(|| {
        refuse(
          path,
          "a .svelte that is not `<name>.ts.svelte` or `<name>.js.svelte`",
        )
      })?;
    let digest = path.with_file_name([stem, ".svelte-digest"].concat());
    if !listing.component_digests.contains(&digest) {
      return std::result::Result::Err(refuse(
        path,
        "a printed component with no .svelte-digest beside it",
      ));
    }
  }
  for digest in &listing.component_digests {
    let name = digest
      .file_stem()
      .and_then(|stem| stem.to_str())
      .ok_or_else(|| refuse(digest, "the file name is not UTF-8"))?;
    let typescript = digest.with_file_name([name, ".ts.svelte"].concat());
    let javascript = digest.with_file_name([name, ".js.svelte"].concat());
    for projection in [&typescript, &javascript] {
      if !listing.components.contains(projection) {
        return std::result::Result::Err(refuse(
          projection,
          "a .svelte-digest whose component is missing this projection",
        ));
      }
    }
    let read = |path: &std::path::Path| {
      files
        .get(path)
        .cloned()
        .ok_or_else(|| refuse(path, "no such file in the corpus"))
    };
    let in_pair = |source| crate::oracle_error::OracleError::InPair {
      pair: std::string::String::from(name),
      source: std::boxed::Box::new(source),
    };
    let (model_typescript, model_javascript) =
      crate::digest_file::digest_file(&read(digest)?).map_err(in_pair)?;
    let ts = crate::read_component::read_component(&read(&typescript)?).map_err(in_pair)?;
    let js = crate::read_component::read_component(&read(&javascript)?).map_err(in_pair)?;
    compare(
      ts.digest,
      &model_typescript,
      crate::language::Language::TypeScript,
    )
    .map_err(in_pair)?;
    compare(
      js.digest,
      &model_javascript,
      crate::language::Language::JavaScript,
    )
    .map_err(in_pair)?;
    match (&ts.script, &js.script) {
      (std::option::Option::Some(ts_script), std::option::Option::Some(js_script)) => {
        crate::check_instance_script::check_instance_script(ts_script, js_script)
          .map_err(in_pair)?;
      }
      (std::option::Option::None, std::option::Option::None) => {}
      _ => {
        return std::result::Result::Err(in_pair(crate::oracle_error::OracleError::Component {
          reason: std::string::String::from(
            "one projection has an instance script and the other has none",
          ),
        }));
      }
    }
    match (&ts.module, &js.module) {
      (std::option::Option::Some(module), std::option::Option::None) => {
        crate::check_pair::check_pair(module, "", crate::source_kind::SourceKind::Module)
          .map_err(in_pair)?;
      }
      (std::option::Option::None, std::option::Option::None) => {}
      (_, std::option::Option::Some(_)) => {
        return std::result::Result::Err(in_pair(crate::oracle_error::OracleError::Component {
          reason: std::string::String::from(
            "the JavaScript projection has a module script: only the TypeScript one declares types",
          ),
        }));
      }
    }
    for (script, language) in [
      (&ts.script, crate::language::Language::TypeScript),
      (&ts.module, crate::language::Language::TypeScript),
      (&js.script, crate::language::Language::JavaScript),
    ] {
      if let std::option::Option::Some(text) = script {
        crate::check_raw_text::check_raw_text(text, language).map_err(in_pair)?;
      }
    }
  }
  std::result::Result::Ok(listing.component_digests.len())
}

/// A refusal about one path.
fn refuse(path: &std::path::Path, reason: &str) -> crate::oracle_error::OracleError {
  crate::oracle_error::OracleError::Corpus {
    file: path.display().to_string(),
    reason: std::string::String::from(reason),
  }
}

/// One projection's reading against the model's digest of it.
fn compare(
  found: std::string::String,
  expected: &str,
  language: crate::language::Language,
) -> std::result::Result<(), crate::oracle_error::OracleError> {
  if found == expected {
    return std::result::Result::Ok(());
  }
  let first_difference = found
    .bytes()
    .zip(expected.bytes())
    .position(|(left, right)| left != right)
    .unwrap_or_else(|| found.len().min(expected.len()));
  std::result::Result::Err(crate::oracle_error::OracleError::DigestMismatch {
    language,
    expected: std::string::String::from(expected),
    found,
    first_difference,
  })
}

#[cfg(test)]
mod tests {
  /// A good component: its TypeScript projection, its JavaScript one, and the model digests written by hand.
  const TS: &str =
    "<script lang=\"ts\">\n  const a: string = 'x';\n</script>\n<p title=\"t\">{a}</p>\n";
  const JS: &str = "<script>\n  const a = 'x';\n</script>\n<p title=\"t\">{a}</p>\n";
  const DIGEST: &str = "ts (component (script ts (program (const (bind a (ty string)) (str \"x\")))) (markup (element p (attrs (attr title \"t\")) (expr (name a)))))\njs (component (script js (program (const (bind a) (str \"x\")))) (markup (element p (attrs (attr title \"t\")) (expr (name a)))))\n";

  /// The corpus of the directory `corpus` holding `files`, each keyed by its full path.
  fn corpus(
    files: &[(&str, &str)],
  ) -> std::collections::BTreeMap<std::path::PathBuf, std::string::String> {
    files
      .iter()
      .map(|(file, text)| {
        (
          std::path::Path::new("corpus").join(file),
          std::string::String::from(*text),
        )
      })
      .collect()
  }

  fn refusal(
    files: &std::collections::BTreeMap<std::path::PathBuf, std::string::String>,
  ) -> std::string::String {
    match super::check_svelte_corpus(std::path::Path::new("corpus"), files) {
      std::result::Result::Err(error) => error.to_string(),
      std::result::Result::Ok(count) => std::panic!("expected a refusal, got {count}"),
    }
  }

  #[test]
  fn a_good_component_is_counted() {
    // Test: one component whose projections read as their model digests, beside a program pair the check ignores,
    // is counted once.
    // Justification: the positive control for the refusals below.
    let files = corpus(&[
      ("c.ts.svelte", TS),
      ("c.js.svelte", JS),
      ("c.svelte-digest", DIGEST),
      ("p.classic.ts", "x"),
    ]);
    std::assert_eq!(
      super::check_svelte_corpus(std::path::Path::new("corpus"), &files).ok(),
      std::option::Option::Some(1)
    );
  }

  #[test]
  fn each_way_a_component_can_fail_is_refused_by_name() {
    // Test: no component; a misnamed `.svelte`; a projection with no digest; a digest missing its JavaScript
    // projection; a digest that differs from the reading (by one letter in the text attribute, in either projection's
    // line); a JavaScript
    // script that is not the TypeScript one erased; and a script in one projection only.
    // Justification: each is a way a printed component could escape the check unread or read wrongly.
    std::assert!(refusal(&corpus(&[("p.classic.ts", "x")])).contains("no Svelte component"));
    std::assert!(
      refusal(&corpus(&[("c.svelte", TS), ("c.svelte-digest", DIGEST)]))
        .contains("<name>.ts.svelte")
    );
    std::assert!(
      refusal(&corpus(&[("c.ts.svelte", TS), ("d.svelte-digest", DIGEST)]))
        .contains("no .svelte-digest")
    );
    std::assert!(
      refusal(&corpus(&[("c.ts.svelte", TS), ("c.svelte-digest", DIGEST)]))
        .contains("missing this projection")
    );
    let tampered = DIGEST.replacen("(attr title \"t\")", "(attr title \"u\")", 1);
    let message = refusal(&corpus(&[
      ("c.ts.svelte", TS),
      ("c.js.svelte", JS),
      ("c.svelte-digest", &tampered),
    ]));
    std::assert!(
      message.contains("TypeScript parses to a different tree"),
      "{message}"
    );
    let tampered = DIGEST.replace(
      "js (component (script js (program (const (bind a) (str \"x\")))) (markup (element p (attrs (attr title \"t\"))",
      "js (component (script js (program (const (bind a) (str \"x\")))) (markup (element p (attrs (attr title \"u\"))",
    );
    let message = refusal(&corpus(&[
      ("c.ts.svelte", TS),
      ("c.js.svelte", JS),
      ("c.svelte-digest", &tampered),
    ]));
    std::assert!(
      message.contains("JavaScript parses to a different tree"),
      "{message}"
    );
    let other_program = JS.replace("'x'", "'y'");
    let other_digest = DIGEST.replace(
      "js (component (script js (program (const (bind a) (str \"x\"))))",
      "js (component (script js (program (const (bind a) (str \"y\"))))",
    );
    let message = refusal(&corpus(&[
      ("c.ts.svelte", TS),
      ("c.js.svelte", &other_program),
      ("c.svelte-digest", &other_digest),
    ]));
    std::assert!(
      message.contains("the erased TypeScript differs"),
      "{message}"
    );
    let scriptless = "<p title=\"t\">{a}</p>\n";
    let scriptless_digest = DIGEST.replace(
      "js (component (script js (program (const (bind a) (str \"x\")))) (markup",
      "js (component (markup",
    );
    let message = refusal(&corpus(&[
      ("c.ts.svelte", TS),
      ("c.js.svelte", scriptless),
      ("c.svelte-digest", &scriptless_digest),
    ]));
    std::assert!(
      message.contains("one projection has an instance script"),
      "{message}"
    );
  }

  #[test]
  fn a_module_script_is_typescript_only_and_holds_types_alone() {
    // Test: a module script holding only `declare var` in the TypeScript projection passes; one holding a value
    // (its digest matching, so only the erasure can catch it) is refused as an unerased difference; and a module
    // script in the JavaScript projection is refused by name.
    // Justification: the module script exists to declare `trustedTypes` for the TypeScript reader; a printer that put
    // a value there, or wrote one into the JavaScript, would change the component's run time unread.
    let module =
      |body: &str| ["<script module lang=\"ts\">\n  ", body, "\n</script>\n", TS].concat();
    let module_digest = |program: &str| {
      DIGEST.replacen(
        "ts (component (script",
        &["ts (component (module ts (program ", program, ")) (script"].concat(),
        1,
      )
    };
    let declared = module("declare var b: string;");
    let declared_digest = module_digest("(declare var (bind b (ty string)))");
    std::assert_eq!(
      super::check_svelte_corpus(
        std::path::Path::new("corpus"),
        &corpus(&[
          ("c.ts.svelte", &declared),
          ("c.js.svelte", JS),
          ("c.svelte-digest", &declared_digest),
        ],)
      )
      .ok(),
      std::option::Option::Some(1)
    );
    let valued = module("const b = 1;");
    let valued_digest = module_digest("(const (bind b) (num 0x3ff0000000000000))");
    let message = refusal(&corpus(&[
      ("c.ts.svelte", &valued),
      ("c.js.svelte", JS),
      ("c.svelte-digest", &valued_digest),
    ]));
    std::assert!(
      message.contains("the erased TypeScript differs"),
      "{message}"
    );
    let js_module = [
      "<script module lang=\"ts\">\n  declare var b: string;\n</script>\n",
      JS,
    ]
    .concat();
    let js_module_digest = declared_digest.replacen(
      "js (component (script",
      "js (component (module ts (program (declare var (bind b (ty string))))) (script",
      1,
    );
    let message = refusal(&corpus(&[
      ("c.ts.svelte", &declared),
      ("c.js.svelte", &js_module),
      ("c.svelte-digest", &js_module_digest),
    ]));
    std::assert!(
      message.contains("the JavaScript projection has a module script"),
      "{message}"
    );
  }

  #[test]
  fn a_script_that_spells_a_hazard_raw_is_refused_though_it_reads_as_its_model() {
    // Test: with each projection's `'x'` made the value `<script>`, a component that spells its `<` escaped in both
    // projections is counted; one that spells it raw in the TypeScript instance script only, or in the JavaScript one
    // only, is refused as a raw `<script` in that projection's script text; and one whose TypeScript module script
    // holds a raw U+2028 between two tokens is refused as that separator, each at its byte offset in the script's text.
    // Justification: html5ever reads either spelling as the script's text, oxc reads one value from both, and the
    // digest writes the value, so the reading, the digest and the erasure check all pass the raw one; only the
    // raw-text scan sees how the printer spelled it, and each script element is where the printer writes program text.
    let digest = DIGEST.replace("(str \"x\")", "(str \"<script>\")");
    let ts = |value: &str| TS.replace("'x'", value);
    let js = |value: &str| JS.replace("'x'", value);
    let escaped = "'\\u003cscript>'";
    let raw = "'<script>'";
    std::assert_eq!(
      super::check_svelte_corpus(
        std::path::Path::new("corpus"),
        &corpus(&[
          ("c.ts.svelte", &ts(escaped)),
          ("c.js.svelte", &js(escaped)),
          ("c.svelte-digest", &digest),
        ],)
      )
      .ok(),
      std::option::Option::Some(1)
    );
    let module = [
      "<script module lang=\"ts\">\n  declare var b:\u{2028}string;\n</script>\n",
      &ts(escaped),
    ]
    .concat();
    let module_digest = digest.replacen(
      "ts (component (script",
      "ts (component (module ts (program (declare var (bind b (ty string))))) (script",
      1,
    );
    for (name, typescript, javascript, digests, hazard, language, offset) in [
      (
        "raw-ts",
        ts(raw),
        js(escaped),
        &digest,
        "<script",
        crate::language::Language::TypeScript,
        22,
      ),
      (
        "raw-js",
        ts(escaped),
        js(raw),
        &digest,
        "<script",
        crate::language::Language::JavaScript,
        14,
      ),
      (
        "raw-module",
        module,
        js(escaped),
        &module_digest,
        "\u{2028}",
        crate::language::Language::TypeScript,
        17,
      ),
    ] {
      let files = corpus(&[
        ("c.ts.svelte", &typescript),
        ("c.js.svelte", &javascript),
        ("c.svelte-digest", digests),
      ]);
      match super::check_svelte_corpus(std::path::Path::new("corpus"), &files) {
        std::result::Result::Err(crate::oracle_error::OracleError::InPair { source, .. }) => {
          std::assert!(
            std::matches!(
              *source,
              crate::oracle_error::OracleError::RawHazard {
                hazard: found,
                language: projection,
                offset: at,
              } if found == hazard && projection == language && at == offset
            ),
            "{name}: {source:?}"
          );
        }
        other => std::panic!("{name}: {other:?}"),
      }
    }
  }
}
