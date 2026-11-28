//! Test: a caller cannot name a filesystem or Node capability.
//! Justification: a check over Capability::ALL alone could miss a public name left out of the table.
//!
//! Revision History
//! - 2026-11-28T22:19:30Z @AI(PRD-875-EXT TW-10 E1, on Scott's ruling "Four environments"): NEW.

type Capability = typewright::domain::environment::capability::Capability;

fn main() {
  let _ = Capability::Fs;
  let _ = Capability::Node;
}
