//! `typewright-mutate`: the mutation-gate runner. All of the work is in the library (`dispatch`); this only turns
//! its result into the process exit code (0 to 7, see `GateExit`).
//!
//! Revision History
//! - 2026-10-28T14:00:00Z @AI(typewright-v1 P14 phase 4): NEW.
//! - 2026-11-15T00:04:00Z @AI(typewright-v1 audit): `#![forbid(unsafe_code)]`, as the library carries.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#![forbid(unsafe_code)]

extern crate sha2 as _;
extern crate thiserror as _;

fn main() -> std::process::ExitCode {
  let arguments: std::vec::Vec<std::string::String> = std::env::args().skip(1).collect();
  std::process::ExitCode::from(
    u8::try_from(typewright_mutate::dispatch::dispatch(&arguments).code()).unwrap_or(2),
  )
}
