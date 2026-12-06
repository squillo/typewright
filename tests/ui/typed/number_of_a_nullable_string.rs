//! Test: `Number(x)` of a `string | null`, as `getAttribute` gives, does not compile.
//! Justification: `Number(null)` is `0`, a number a missing attribute would pass off as data; `Block::number_of` takes
//! a `string` only, so the attribute is narrowed (`guard_not_null`) before it is converted (tour gap G8).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("button");
      let found = document.query_selector(&selector)?;
      let more = b.constant("more", &found)?;
      let more = b.guard_not_null(&more)?;
      let name = b.string("data-page");
      let raw = more.get_attribute(&name)?;
      let _ = b.number_of(&raw);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T18:15:06Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
