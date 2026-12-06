//! `typewright-dom-gen`: writes the generated files into the typewright checkout `crate_root` names (the one above
//! this root unless `TYPEWRIGHT_ROOT` names another).
//!
//! Run `cargo run --locked` in `dom-gen/`. It writes what `generated_files::generated_files` returns, each file
//! whole, making its directory if need be, and prints each path; on a refusal it writes nothing and exits non-zero.
//! A file below `src/rust/dom/` that it did not write is a generated file left behind: it is named, never deleted,
//! and the run exits non-zero. `tests/fresh.rs` fails until the written files are checked in, and until the crate's
//! `dom-*` features are the ones it prints.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): NEW.
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): makes each file's directory, names a file left behind below `src/rust/dom/`, and prints the `dom-*` features.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): the checkout is `crate_root::crate_root()`; by hand, with `TYPEWRIGHT_ROOT` unset, it is the one above this root as before. No test runs this bin, so the mutation runner's snapshot is never written into.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;
extern crate toml as _;

fn main() -> std::process::ExitCode {
  let root = typewright_dom_gen::crate_root::crate_root();
  let generated = match typewright_dom_gen::generated_files::generated_files(&root) {
    std::result::Result::Ok(generated) => generated,
    std::result::Result::Err(error) => {
      std::eprintln!("{error}");
      return std::process::ExitCode::FAILURE;
    }
  };
  for (path, text) in &generated.files {
    let target = root.join(path);
    let written = target
      .parent()
      .map_or(std::result::Result::Ok(()), std::fs::create_dir_all)
      .and_then(|()| std::fs::write(&target, text));
    if let std::result::Result::Err(error) = written {
      std::eprintln!("{path}: {error}");
      return std::process::ExitCode::FAILURE;
    }
    std::println!("wrote {path}");
  }
  for (feature, needs) in &generated.features {
    let needs: std::vec::Vec<std::string::String> = needs
      .iter()
      .map(|need| std::format!("\"{need}\""))
      .collect();
    std::println!("feature {feature} = [{}]", needs.join(", "));
  }
  let left: std::vec::Vec<std::string::String> =
    typewright_dom_gen::files_under::files_under(&root, "src/rust/dom")
      .into_iter()
      .filter(|path| !generated.files.iter().any(|(written, _)| written == path))
      .collect();
  for path in &left {
    std::eprintln!("{path} is no longer generated: delete it");
  }
  if left.is_empty() {
    std::process::ExitCode::SUCCESS
  } else {
    std::process::ExitCode::FAILURE
  }
}
