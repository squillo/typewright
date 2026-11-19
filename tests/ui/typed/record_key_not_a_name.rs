//! Test: reading a record at a key that is not a declared name does not compile.
//! Justification: the own-property guard reads the key twice (`call(r, k) ? r[k] : undefined`), so Scott's ruling
//! "Own-property guard" requires the record and the key to be declared names; a literal or a call would be
//! evaluated twice.

fn main() {
  let _ = typewright::domain::typed::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::HouseClassic,
    |b| {
      let one = b.number(1.0);
      let scores = b.record("scores", &[("a", &one)])?;
      let key = b.string("a");
      let _ = b.record_get(&scores, &key)?;
      std::result::Result::Ok(())
    },
  );
}
