//! A run-time URL cannot supply the script source constant.
//!
//! Revision History
//! - 2026-11-28T21:08:42Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Compile-fail pin for a run-time source.


fn main() {
  // Test: try to use a run-time string for a script source.
  // Justification: the emitted request must name a URL chosen in the consumer's Rust source.
  let runtime = std::env::args().nth(1).unwrap();
  struct Source;
  impl typewright::rust::script_url::ScriptUrl for Source {
    const URL: &'static str = runtime.as_str();
  }
}
