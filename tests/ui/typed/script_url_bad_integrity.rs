//! `script_url!` refuses a malformed integrity digest, at `cargo check`: another algorithm, one character short,
//! and a base64url character.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. `tests/suite/foreign_globals.rs::a_malformed_digest_fails_before_emission`, which asserted `BuildError::InvalidScriptIntegrity` at run time, with the same three sources.

struct OtherAlgorithm;

typewright::script_url! {
  impl ScriptUrl for OtherAlgorithm {
    const URL = "https://scripts.example/v1/a.js";
    const INTEGRITY = "sha256-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
  }
}

struct Short;

typewright::script_url! {
  impl ScriptUrl for Short {
    const URL = "https://scripts.example/v1/b.js";
    const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+L";
  }
}

struct UrlSafe;

typewright::script_url! {
  impl ScriptUrl for UrlSafe {
    const URL = "https://scripts.example/v1/c.js";
    const INTEGRITY = "sha384-xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+L_";
  }
}

fn main() {}
