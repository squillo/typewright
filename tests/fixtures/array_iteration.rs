//! One typed program for the projection pins, the parser oracle and the execution vector.
//!
//! Revision History
//! - 2026-11-28T20:39:52Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): NEW.
//! - 2026-11-29T17:40:44Z @AI(typewright-v1 typed fixes, on the owner's ruling "Predicate takes T | undefined"): Use a predicate that selects present numbers.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let xs = b.constant(
        "xs",
        &b.array(&b.number(2.0), &[&b.number(1.0), &b.number(3.0)])?,
      )?;
      let test = b
        .arrow1::<typewright::rust::ts_number::TsNumber, _, _>("item", |inner, item| {
          std::result::Result::Ok(item.strict_ne(&inner.number(1.0)))
        })?;
      let keep = b.constant("keep", &test)?;
      b.constant("mapped", &xs.map(&keep)?)?;
      b.constant("filtered", &xs.filter(&keep)?)?;
      let present = b.arrow1::<typewright::rust::or_undefined::OrUndefined<
        typewright::rust::ts_number::TsNumber,
      >, _, _>("item", |inner, item| {
        Ok(item.is_undefined().strict_eq(&inner.boolean(false)))
      })?;
      let present = b.constant("present", &present)?;
      let found = b.constant("found", &xs.find(&present)?)?;
      let first = b.guard_defined(&found)?;
      b.constant("first", &first)?;
      b.constant("any", &xs.some(&keep)?)?;
      b.constant("all", &xs.every(&keep)?)?;
      let combine = b.arrow2::<typewright::rust::ts_boolean::TsBoolean, typewright::rust::ts_number::TsNumber, _, _>(
        ["seen", "item"], |inner, seen, item| {
          let hit = inner.constant("hit", &item.strict_eq(&inner.number(2.0)))?;
          std::result::Result::Ok(seen.or(&hit))
        }
      )?;
      let fold = b.constant("fold", &combine)?;
      b.constant("reduced", &xs.reduce(&fold, &b.boolean(false))?)?;
      let never = b.arrow1("n", |inner, n| {
        std::result::Result::Ok(n.strict_eq(&inner.number(9.0)))
      })?;
      let empty = b.constant("empty", &xs.filter(&never)?)?;
      b.constant("missing", &empty.find(&present)?)?;
      b.constant("seed", &empty.reduce(&fold, &b.boolean(true))?)?;
      let visited = b.constant("visited", &b.array(&b.number(0.0), &[])?)?;
      let visit = b.void_arrow1("item", |inner, item| inner.run(&visited.push(item)?))?;
      b.run(&xs.for_each(&visit)?)
    },
  )
}
