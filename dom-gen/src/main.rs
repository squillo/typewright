//! `typewright-dom-gen`: writes the generated files into the crate checked out above this root.
//!
//! Run `cargo run --locked` in `dom-gen/`. It writes what `generated_files::generated_files` returns, each file
//! whole, and prints each path; on a refusal it writes nothing and exits non-zero. `tests/fresh.rs` fails until the
//! written files are checked in.
//!
//! Revision History
//! - 2026-11-21T01:08:15Z @AI(PRD-875-EXT TW-7 step (b), on Scott's rulings "Refuse every lib name" and "Two tables"): NEW.

extern crate oxc as _;
extern crate serde as _;
extern crate sha2 as _;
extern crate syn as _;
extern crate thiserror as _;
extern crate toml as _;

fn main() -> std::process::ExitCode {
  let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
  match typewright_dom_gen::generated_files::generated_files(&root) {
    std::result::Result::Ok(files) => {
      for (path, text) in files {
        if let std::result::Result::Err(error) = std::fs::write(root.join(&path), text) {
          std::eprintln!("{path}: {error}");
          return std::process::ExitCode::FAILURE;
        }
        std::println!("wrote {path}");
      }
      std::process::ExitCode::SUCCESS
    }
    std::result::Result::Err(error) => {
      std::eprintln!("{error}");
      std::process::ExitCode::FAILURE
    }
  }
}
