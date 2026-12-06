//! `install_node_list`: the members `NodeList.prototype` takes from `Array.prototype`.
//!
//! The standard gives an interface with an indexed getter and an integer `length` its `forEach`, `entries`,
//! `keys`, `values` and `@@iterator` as the very functions of `Array.prototype` (the iterator is
//! `Array.prototype.values`). So they are COPIED from there, not rewritten: the same function objects, and
//! only those. Nothing else of `Array.prototype` is copied, so `map`, `filter`, `slice` and the rest stay
//! absent, as they are on a browser's NodeList. The members are non-enumerable, writable and configurable.
//! `item` is a native method installed with the other methods (`install_methods`).
//!
//! Revision History
//! - 2026-10-24T21:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The members copied from `Array.prototype`, by name.
const COPIED: [&str; 4] = ["forEach", "entries", "keys", "values"];

/// Installs the copied members on `NodeList.prototype`.
pub fn install_node_list(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  let prototype = crate::dom::protos::entry("NodeList", context)?;
  let array_prototype = context.intrinsics().constructors().array().prototype();
  let define = |key: boa_engine::property::PropertyKey,
                value: boa_engine::JsValue,
                context: &mut boa_engine::Context| {
    prototype
      .define_property_or_throw(
        key,
        boa_engine::property::PropertyDescriptor::builder()
          .value(value)
          .writable(true)
          .enumerable(false)
          .configurable(true),
        context,
      )
      .map(|_| ())
  };
  for name in COPIED {
    let function = array_prototype.get(boa_engine::JsString::from(name), context)?;
    define(boa_engine::JsString::from(name).into(), function, context)?;
  }
  let values = array_prototype.get(boa_engine::JsString::from("values"), context)?;
  define(boa_engine::JsSymbol::iterator().into(), values, context)?;
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_prototype_takes_exactly_the_array_members_the_standard_names() {
    // Test: `NodeList.prototype.forEach`, `entries`, `keys` and `values` are the SAME function objects as
    // `Array.prototype`'s; its `@@iterator` is `Array.prototype.values`; and it has none of `map`, `filter`,
    // `slice`, `indexOf`, `push` or `join`.
    // Justification: copying (not rewriting) is what the standard says, and the absences are what keep a
    // NodeList from passing for an array.
    let mut world = crate::test_world::world();
    let prototype = match crate::dom::protos::entry("NodeList", &mut world.context) {
      std::result::Result::Ok(prototype) => prototype,
      std::result::Result::Err(error) => std::panic!("NodeList.prototype: {error:?}"),
    };
    let array_prototype = world
      .context
      .intrinsics()
      .constructors()
      .array()
      .prototype();
    for name in ["forEach", "entries", "keys", "values"] {
      let mine = prototype.get(boa_engine::JsString::from(name), &mut world.context);
      let theirs = array_prototype.get(boa_engine::JsString::from(name), &mut world.context);
      match (mine, theirs) {
        (Ok(mine), Ok(theirs)) => {
          std::assert!(mine.is_callable(), "{name}");
          std::assert_eq!(mine.as_object(), theirs.as_object(), "{name}");
        }
        other => std::panic!("{name}: {other:?}"),
      }
    }
    let iterator = prototype.get(boa_engine::JsSymbol::iterator(), &mut world.context);
    let values = array_prototype.get(boa_engine::JsString::from("values"), &mut world.context);
    match (iterator, values) {
      (Ok(iterator), Ok(values)) => std::assert_eq!(iterator.as_object(), values.as_object()),
      other => std::panic!("@@iterator: {other:?}"),
    }
    for name in ["map", "filter", "slice", "indexOf", "push", "join"] {
      std::assert!(
        matches!(prototype.get(boa_engine::JsString::from(name), &mut world.context), Ok(v) if v.is_undefined()),
        "{name} must be absent"
      );
    }
  }
}
