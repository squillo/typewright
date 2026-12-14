//! A run-time URL cannot supply the script source constant.
//!
//! Revision History
//! - 2026-11-28T21:08:42Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Compile-fail pin for a run-time source.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): the source is declared with `script_url!`, the only implementation of the now sealed `ScriptUrl`; the run-time value is still refused.


fn main() {
  // Test: try to use a run-time string for a script source.
  // Justification: the emitted request must name a URL chosen in the consumer's Rust source.
  let runtime = std::env::args().nth(1).unwrap();
  struct Source;
  typewright::script_url! {
    impl ScriptUrl for Source {
      const URL = runtime.as_str();
    }
  }
}
