//! Test: a state record's literal that names a field the record does not have does not compile.
//! Justification: the field set is closed; a field the declaration does not list has no annotation, no handle and no
//! place in the object type.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

typewright::state_record! {
  pub struct Visit {
    pub url: typewright::rust::ts_string::TsString,
    pub count: typewright::rust::ts_number::TsNumber,
  }
}

type Page<'s, 'b> = typewright::rust::block::Block<'s, 'b, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>;

fn build(b: &mut Page<'_, '_>) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  b.state::<Visit>("visit", Visit { url: b.string("/"), count: b.number(0.0), colour: b.string("red") })?;
  std::result::Result::Ok(())
}

fn main() {}
