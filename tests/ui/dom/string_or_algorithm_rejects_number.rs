//! A hash identifier refuses a number.
//!
//! Revision History
//! - 2026-11-29T20:12:32Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): NEW.

// Test: supply a number for the required hash algorithm.
// Justification: only strings and Algorithm dictionaries may fill this field.
fn wrong<'s>(
  name: &typewright::rust::ex::Ex<'s, typewright::rust::ts_string::TsString>,
  number: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>,
) {
  let _ = typewright::rust::dom::crypto::rsa_hashed_import_params::RsaHashedImportParams::new(name, number);
}

fn main() {}
