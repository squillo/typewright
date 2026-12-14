//! `ScriptUrl` is sealed: an `impl` written by hand, which `script_url!` would have checked, does not compile.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

struct Source;

impl typewright::rust::script_url::ScriptUrl for Source {
  const URL: &'static str = "https://scripts.example/v1/sdk.js";
}

fn main() {}
