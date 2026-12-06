//! A dynamic import's path is a compile-time constant: a string made at run time cannot be one.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

struct Computed;

/// A path chosen when the program runs.
fn chosen() -> &'static str {
  if std::env::args().count() > 1 { "a.js" } else { "b.js" }
}

impl typewright::domain::ts_module::static_path::StaticPath for Computed {
  const PATH: &'static str = chosen();
}

fn main() {
  let _ = typewright::domain::ts_module::import_specifier::ImportSpecifier::literal::<Computed>();
}
