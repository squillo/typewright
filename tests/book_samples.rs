//! The book's and the README's Rust samples name only things that exist.
//!
//! No test can compile markdown at run time, so this is the honest version of "the samples are current":
//! every fully qualified `typewright::...` or `typewright_boa::...` path written inside a ```` ```rust ````
//! fence of `TYPEWRIGHT_BOOK/**.md` or `README.md` must resolve against the source tree. A path resolves
//! when its module segments name directories (holding a `mod.rs`) or `.rs` files under the crate's `src/`
//! (`harness/src/` for `typewright_boa`), and every segment after the last module is an identifier that
//! the module's file spells. A sample that names a moved module, a renamed type or a deleted function
//! fails here, naming the file, the path and the segment that did not resolve.
//!
//! WHAT IT DOES NOT PROVE: that a sample compiles, that its arguments have the right types, or that its
//! asserted output is what the code prints. The doctests in `src/` and the byte pins are the authority on
//! those; a sample in the book is a copy.
//!
//! Nothing is skipped silently: a fence that never closes, a file that cannot be read and a book part
//! with no markdown file are failures, and so is a walk that found no fence or no path at all.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-9): NEW.
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.

// The crate's dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (`warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate typewright as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// The crates a sample may name, each with its source root relative to the repository.
const CRATES: [(&str, &str); 2] = [("typewright", "src"), ("typewright_boa", "harness/src")];

/// The book's numbered parts. Each must hold at least one markdown file; the parts in `PARTS_WITH_SAMPLES`
/// must also hold at least one Rust fence.
const PARTS: [&str; 3] = ["1. Getting Started", "2. Fundamentals", "3. Reference"];

/// The parts whose chapters teach by sample. `3. Reference` is tables and holds no Rust fence today; if one
/// is added it is checked like any other.
const PARTS_WITH_SAMPLES: [&str; 2] = ["1. Getting Started", "2. Fundamentals"];

/// The repository root.
fn root() -> std::path::PathBuf {
  std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Whether `ch` can be part of a Rust path as a sample writes one.
fn is_path_char(ch: char) -> bool {
  ch.is_ascii_alphanumeric() || ch == '_' || ch == ':'
}

/// Whether `text` spells `name` as a whole identifier (not as part of a longer one).
fn spells(text: &str, name: &str) -> bool {
  let is_word = |ch: char| ch.is_ascii_alphanumeric() || ch == '_';
  text.match_indices(name).any(|(at, _)| {
    let before = text[..at].chars().next_back();
    let after = text[at + name.len()..].chars().next();
    !before.is_some_and(is_word) && !after.is_some_and(is_word)
  })
}

/// Every markdown file under `directory`, at any depth, sorted.
fn markdown_under(directory: &std::path::Path) -> std::io::Result<Vec<std::path::PathBuf>> {
  let mut found = Vec::new();
  let mut pending = vec![directory.to_path_buf()];
  while let Some(next) = pending.pop() {
    for entry in std::fs::read_dir(&next)? {
      let path = entry?.path();
      if path.is_dir() {
        pending.push(path);
      } else if path.extension().is_some_and(|extension| extension == "md") {
        found.push(path);
      }
    }
  }
  found.sort();
  Ok(found)
}

/// The body of every ```` ```rust ```` fence in `markdown`, in order. A fence that never closes is an error.
fn rust_fences(markdown: &str) -> Result<Vec<String>, String> {
  let mut fences = Vec::new();
  let mut open: Option<Vec<&str>> = None;
  for line in markdown.lines() {
    let trimmed = line.trim_start();
    match (&mut open, trimmed.starts_with("```")) {
      (None, true) if trimmed.starts_with("```rust") => open = Some(Vec::new()),
      (Some(body), true) => {
        fences.push(body.join("\n"));
        open = None;
      }
      (Some(body), false) => body.push(line),
      _ => {}
    }
  }
  match open {
    Some(_) => Err(String::from("a ```rust fence is never closed")),
    None => Ok(fences),
  }
}

/// Every path in `code` that starts at one of `CRATES`, in order, each once.
fn crate_paths(code: &str) -> Vec<String> {
  let mut paths: Vec<String> = Vec::new();
  for (name, _) in CRATES {
    let prefix = [name, "::"].concat();
    for (at, _) in code.match_indices(&prefix) {
      // The crate name must start the path: `my_typewright::x` and `typewright_boa::x` (when looking for
      // `typewright::`) are other names.
      if code[..at].chars().next_back().is_some_and(is_path_char) {
        continue;
      }
      let path: String = code[at..]
        .chars()
        .take_while(|ch| is_path_char(*ch))
        .collect();
      let path = path.trim_end_matches(':').to_string();
      if !paths.contains(&path) {
        paths.push(path);
      }
    }
  }
  paths
}

/// `Ok` when `path` resolves against the source tree under `repository`, else why it does not.
fn resolve(repository: &std::path::Path, path: &str) -> Result<(), String> {
  let mut segments = path.split("::");
  let krate = segments.next().unwrap_or("");
  let source = CRATES
    .iter()
    .find(|(name, _)| *name == krate)
    .map(|(_, source)| repository.join(source))
    .ok_or_else(|| format!("`{krate}` is not a crate of this repository"))?;
  // The file that holds the items of the module reached so far: `lib.rs` at the root, then `mod.rs` of a
  // directory module or the `.rs` file of a file module.
  let mut directory = Some(source.clone());
  let mut holder = source.join("lib.rs");
  let mut in_items = false;
  for segment in segments {
    if segment.is_empty() {
      return Err(String::from("an empty path segment"));
    }
    if !in_items {
      if let Some(here) = &directory {
        let as_directory = here.join(segment);
        let as_file = here.join([segment, ".rs"].concat());
        if as_directory.join("mod.rs").is_file() {
          holder = as_directory.join("mod.rs");
          directory = Some(as_directory);
          continue;
        }
        if as_file.is_file() {
          holder = as_file;
          directory = None;
          continue;
        }
      }
      in_items = true;
    }
    let text =
      std::fs::read_to_string(&holder).map_err(|error| format!("{}: {error}", holder.display()))?;
    if !spells(&text, segment) {
      return Err(format!(
        "`{segment}` is neither a module under, nor an identifier in, {}",
        holder.strip_prefix(repository).unwrap_or(&holder).display()
      ));
    }
  }
  Ok(())
}

#[test]
fn every_path_a_rust_sample_names_exists_in_the_source() -> Result<(), Failure> {
  // Test: every `typewright::` and `typewright_boa::` path inside a Rust fence of the book or the README
  // resolves to a module and identifiers that exist; each numbered part holds markdown, and the parts that
  // teach by sample hold at least one Rust fence.
  // Justification: the book's samples are copies. Without this, a renamed function leaves a sample that
  // names nothing, and no gate notices. An empty walk would pass everything, so the counts are asserted.
  let repository = root();
  let book = repository.join("TYPEWRIGHT_BOOK");
  let mut files = markdown_under(&book)?;
  files.push(repository.join("README.md"));
  let mut problems: Vec<String> = Vec::new();
  let mut fence_count = 0_usize;
  let mut path_count = 0_usize;
  let mut files_per_part = [0_usize; 3];
  let mut fences_per_part = [0_usize; 3];
  for file in &files {
    let shown = file
      .strip_prefix(&repository)
      .unwrap_or(file)
      .display()
      .to_string();
    let text = std::fs::read_to_string(file).map_err(|error| format!("{shown}: {error}"))?;
    let fences = rust_fences(&text).map_err(|error| format!("{shown}: {error}"))?;
    let part = PARTS
      .iter()
      .position(|part| file.starts_with(book.join(part)));
    if let Some(part) = part {
      files_per_part[part] += 1;
      fences_per_part[part] += fences.len();
    }
    fence_count += fences.len();
    for fence in &fences {
      for path in crate_paths(fence) {
        path_count += 1;
        if let Err(reason) = resolve(&repository, &path) {
          problems.push(format!("{shown}: `{path}`: {reason}"));
        }
      }
    }
  }
  for (index, part) in PARTS.iter().enumerate() {
    std::assert!(
      files_per_part[index] > 0,
      "the book part `{part}` holds no markdown file"
    );
    if PARTS_WITH_SAMPLES.contains(part) {
      std::assert!(
        fences_per_part[index] > 0,
        "the book part `{part}` holds no Rust fence"
      );
    }
  }
  std::assert!(
    fence_count > 0 && path_count > 0,
    "{fence_count} fence(s), {path_count} path(s): the walk saw nothing"
  );
  std::println!(
    "book samples: {fence_count} fence(s), {path_count} path(s) in {} file(s)",
    files.len()
  );
  std::assert!(
    problems.is_empty(),
    "a Rust sample names something that does not exist:\n{}",
    problems.join("\n")
  );
  Ok(())
}

#[test]
fn the_resolver_can_fail() {
  // Test: a real function, type, variant and module resolve; a module that does not exist, an item its
  // module does not spell, an item that is only part of a longer name, and a crate that is not ours do not.
  // Justification: the must-fail arm. A resolver that accepted any path would make the test above pass on a
  // book full of dead names.
  let repository = root();
  for real in [
    "typewright::domain::js_literal::encode::encode",
    "typewright::domain::js_literal::quote_style::QuoteStyle::Single",
    "typewright::domain::js_literal",
    "typewright::error::print_error::PrintError",
    "typewright_boa::run_session::run_session",
  ] {
    std::assert_eq!(resolve(&repository, real), Ok(()), "{real}");
  }
  for dead in [
    "typewright::domain::no_such_module::Thing",
    "typewright::domain::js_literal::encode::no_such_function",
    "typewright::domain::js_literal::quote_style::QuoteStyl",
    "typewright_boa::no_such_module",
    "some_other_crate::thing",
  ] {
    std::assert!(resolve(&repository, dead).is_err(), "{dead} resolved");
  }
}

#[test]
fn the_fence_and_path_readers_see_what_is_there() -> Result<(), Failure> {
  // Test: a Rust fence is read and other fences are not; an unclosed Rust fence is an error; a path is cut
  // at the first character a path cannot hold, found once, and not found inside a longer crate name.
  // Justification: the two readers decide what the resolver is asked. A reader that missed fences or paths
  // would shrink the check without failing it.
  let markdown = "text\n```rust\nlet a = typewright::x::Y::new(1);\n```\n```sh\ntypewright::not::rust\n```\n  ```rust,ignore\ntypewright_boa::kit::z(typewright::x::Y::new(2));\n  ```\n";
  let fences = rust_fences(markdown)?;
  std::assert_eq!(fences.len(), 2);
  std::assert_eq!(crate_paths(&fences[0]), ["typewright::x::Y::new"]);
  std::assert_eq!(
    crate_paths(&fences[1]),
    ["typewright::x::Y::new", "typewright_boa::kit::z"]
  );
  std::assert!(rust_fences("```rust\nlet a = 1;\n").is_err());
  std::assert_eq!(crate_paths("my_typewright::a::b"), Vec::<String>::new());
  std::assert!(spells("pub fn encode(", "encode") && !spells("pub fn encode_into(", "encode"));
  Ok(())
}
