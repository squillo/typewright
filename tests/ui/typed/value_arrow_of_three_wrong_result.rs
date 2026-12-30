//! Test: an arrow of three parameters typed to give a string cannot give its number parameter.
//! Justification: at every width, a body must give a value of the arrow's declared result type (the owner's ruling
//! "0 and 3-5 (Recommended)"); the wrong result is a bound value the closure returns, so rustc's diagnostic stays in
//! this file.
//!
//! Revision History
//! - 2026-12-30T02:15:50Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "0 and 3-5 (Recommended)"): NEW.

fn build(block: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _ = block.arrow3::<
    typewright::rust::ts_number::TsNumber,
    typewright::rust::ts_string::TsString,
    typewright::rust::ts_boolean::TsBoolean,
    typewright::rust::ts_string::TsString,
    _,
  >(["count", "label", "on"], |_, count, _, _| {
    let wrong: std::result::Result<_, typewright::error::build_error::BuildError> = std::result::Result::Ok((**count).clone());
    wrong
  });
}

fn main() {}
