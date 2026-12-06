//! `trusted_markup`: what an HTML sink takes from `value` under the host's Trusted Types.
//!
//! This is the standard's "get Trusted Type compliant string", for the host's two cases. A host with no Trusted
//! Types gives `None`, and the sink converts the value as it always has. An enforcing host gives the text of a
//! `TrustedHTML` its policies minted, found by identity in the `trusted_html` list. Anything else is a `TypeError`
//! naming the sink, before the sink records anything. The header lists no `default` policy to convert a string, so
//! the refusal covers a string, `null`, and an object that only looks like a `TrustedHTML`.
//!
//! Revision History
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The minted text `value` stands for at the sink `sink`, `None` when the host does not enforce, or the refusal.
pub fn trusted_markup(
  value: &boa_engine::JsValue,
  sink: &str,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::option::Option<std::string::String>> {
  let minted = crate::host::registry::object(context)?
    .get(boa_engine::JsString::from("trusted_html"), context)?;
  let std::option::Option::Some(minted) = minted.as_object() else {
    // Only an enforcing host has the list: this host has no Trusted Types.
    return std::result::Result::Ok(std::option::Option::None);
  };
  let minted = boa_engine::object::builtins::JsArray::from_object(minted)?;
  if let std::option::Option::Some(object) = value.as_object() {
    for index in 0..minted.length(context)? {
      let row = minted.get(index, context)?.as_object().ok_or_else(|| {
        crate::host::type_error::type_error("a minted TrustedHTML row is not an array")
      })?;
      let row = boa_engine::object::builtins::JsArray::from_object(row)?;
      let held = row.get(0, context)?;
      if held
        .as_object()
        .is_some_and(|held| boa_engine::JsObject::equals(&held, &object))
      {
        return std::result::Result::Ok(std::option::Option::Some(
          row
            .get(1, context)?
            .to_string(context)?
            .to_std_string_escaped(),
        ));
      }
    }
  }
  let refusal = std::format!("{sink}: this document requires 'TrustedHTML' assignment");
  std::result::Result::Err(crate::host::type_error::type_error(&refusal))
}

#[cfg(test)]
mod tests {
  fn text(value: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(value))
  }

  #[test]
  fn a_host_with_no_trusted_types_leaves_every_value_to_the_sink() -> boa_engine::JsResult<()> {
    // Test: in the default world (no Trusted Types), a string, `null` and a plain object each give `None`.
    // Justification: that host is every vector written before Trusted Types, and its sinks convert as they always
    // have; refusing there would fail every one of them.
    let mut world = crate::test_world::world();
    for value in [
      text("<b>x</b>"),
      boa_engine::JsValue::null(),
      boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto()),
    ] {
      std::assert_eq!(
        super::trusted_markup(&value, "innerHTML", &mut world.context)?,
        std::option::Option::None,
        "{value:?}"
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn an_enforcing_host_gives_each_minted_value_its_own_text() -> boa_engine::JsResult<()> {
    // Test: two values minted through a policy, `<b>1</b>` then `<b>2</b>`, each give back their own text.
    // Justification: the lookup is by identity; a host that answered with the first row, or any row, would put
    // one policy result where another was written.
    let mut world = crate::test_world::enforcing_world();
    let first = crate::test_world::trusted_html("<b>1</b>", &mut world.context)?;
    let second = crate::test_world::trusted_html("<b>2</b>", &mut world.context)?;
    std::assert_eq!(
      super::trusted_markup(&second, "innerHTML", &mut world.context)?,
      std::option::Option::Some(std::string::String::from("<b>2</b>"))
    );
    std::assert_eq!(
      super::trusted_markup(&first, "innerHTML", &mut world.context)?,
      std::option::Option::Some(std::string::String::from("<b>1</b>"))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn an_enforcing_host_refuses_a_string_null_and_a_look_alike_naming_the_sink()
  -> boa_engine::JsResult<()> {
    // Test: with a value already minted, a string, `null`, `undefined`, a plain object, and an object with
    // `TrustedHTML.prototype` that no policy made are each a `TypeError` naming the sink and the requirement.
    // Justification: this is what `require-trusted-types-for 'script'` does in a browser. A look-alike passing
    // would mean a sink accepts markup no policy saw.
    let mut world = crate::test_world::enforcing_world();
    let _minted = crate::test_world::trusted_html("<b>x</b>", &mut world.context)?;
    let look_alike = boa_engine::JsObject::with_object_proto(world.context.intrinsics());
    look_alike.set_prototype(std::option::Option::Some(crate::host::registry::entry(
      "TrustedHTML",
      &mut world.context,
    )?));
    for value in [
      text("<b>x</b>"),
      boa_engine::JsValue::null(),
      boa_engine::JsValue::undefined(),
      boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto()),
      boa_engine::JsValue::from(look_alike),
    ] {
      let (error, message) =
        match super::trusted_markup(&value, "insertAdjacentHTML", &mut world.context) {
          std::result::Result::Ok(found) => std::panic!("{value:?} was accepted as {found:?}"),
          std::result::Result::Err(error) => match error.into_opaque(&mut world.context) {
            std::result::Result::Ok(thrown) => {
              crate::test_world::describe(&thrown, &mut world.context)
            }
            std::result::Result::Err(error) => std::panic!("the refusal is not a value: {error:?}"),
          },
        };
      std::assert_eq!(error, "TypeError", "{value:?}");
      std::assert!(
        message.contains("insertAdjacentHTML") && message.contains("requires 'TrustedHTML'"),
        "{value:?}: {message}"
      );
    }
    std::result::Result::Ok(())
  }
}
