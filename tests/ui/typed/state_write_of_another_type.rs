//! Test: writing a string into a state record's number field does not compile, and nor does reading a field the
//! record does not have.
//! Justification: a write is typed by the field it writes, exactly, and only the declared fields have handles.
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
  let visit = b.state::<Visit>("visit", Visit { url: b.string("/"), count: b.number(0.0) })?;
  let fields = visit.places()?;
  b.set_field(&fields.count, &b.string("one"))?;
  let _ = fields.total.get();
  std::result::Result::Ok(())
}

fn main() {}
