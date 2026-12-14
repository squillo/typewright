//! `script_url!` refuses a URL the loader would refuse, at `cargo check`.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. The bad-URL half of `tests/suite/foreign_globals.rs::each_source_is_listed_once_and_bad_urls_fail_before_emission`, which asserted `BuildError::InvalidScriptUrl` at run time, with the same URL.

struct Invalid;

typewright::script_url! {
  impl ScriptUrl for Invalid {
    const URL = "/asset.js";
  }
}

fn main() {}
