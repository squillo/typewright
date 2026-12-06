//! `element.innerHTML = value`: the HTML sink, RECORDED and never parsed.
//!
//! The value is converted as WebIDL converts it for `innerHTML` (`[LegacyNullToEmptyString]`: `null` is the
//! empty string, anything else its string, so `undefined` is `"undefined"`) and appended to the effects log
//! as an `InnerHtml` write, verbatim. The element's children are NOT changed: what parsed markup does to a
//! page is not something Boa can certify (plan D9; the design book ch15 §527), so the vector compares the
//! recorded string with the typed `TrustedHtml` the program was built from. A receiver that is not an
//! element is a `TypeError`.
//!
//! A document that enforces Trusted Types takes the text of a `TrustedHTML` its policies minted and refuses
//! anything else, `null` included, with a `TypeError` before recording (`trusted_markup`); the conversion above
//! is for a document that does not.
//!
//! Revision History
//! - 2026-10-24T21:05:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): the value goes through `trusted_markup` first, so an enforcing document records a minted text and refuses a string; two tests for it.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native setter of `Element.prototype.innerHTML`.
pub fn inner_html_set(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "innerHTML")?;
  crate::dom::attributes_of::attributes_of(&element, "innerHTML", context)?;
  let value = arguments
    .first()
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined);
  let markup = match crate::host::trusted_markup::trusted_markup(&value, "innerHTML", context)? {
    std::option::Option::Some(minted) => minted,
    std::option::Option::None if value.is_null() => std::string::String::new(),
    std::option::Option::None => value.to_string(context)?.to_std_string_escaped(),
  };
  crate::host::record_html_sink::record_html_sink(
    typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
    std::option::Option::None,
    &markup,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}

#[cfg(test)]
mod tests {
  /// The markup the effects log holds after `inner_html_set(value)` on the test element.
  fn recorded_for(value: boa_engine::JsValue) -> std::string::String {
    let mut world = crate::test_world::world();
    let this = boa_engine::JsValue::from(world.element.clone());
    if let std::result::Result::Err(error) =
      super::inner_html_set(&this, &[value], &mut world.context)
    {
      std::panic!("the setter refused: {error:?}");
    }
    match crate::host::read_effects::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => match log.effects.as_slice() {
        [
          typewright::domain::vectors::host::host_effect::HostEffect::HtmlSinkWrite {
            api,
            html,
            position,
            ..
          },
        ] => {
          std::assert_eq!(
            *api,
            typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml
          );
          std::assert_eq!(*position, std::option::Option::None);
          html.clone()
        }
        other => std::panic!("expected exactly one sink write, got {other:?}"),
      },
      std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
    }
  }

  #[test]
  fn null_is_the_empty_string_and_every_other_value_is_its_string() {
    // Test: `null` records `""`; `undefined` records `"undefined"`; the number 5 records `"5"`; a string is
    // recorded as it is.
    // Justification: `innerHTML` is `[LegacyNullToEmptyString]`: `el.innerHTML = null` clears the element in
    // a browser rather than writing the text "null". A typed write can only hold a string, so these values
    // can only be tested here, where the native is called directly.
    std::assert_eq!(recorded_for(boa_engine::JsValue::null()), "");
    std::assert_eq!(recorded_for(boa_engine::JsValue::undefined()), "undefined");
    std::assert_eq!(recorded_for(boa_engine::JsValue::from(5)), "5");
    std::assert_eq!(
      recorded_for(boa_engine::JsValue::from(boa_engine::JsString::from("<b>"))),
      "<b>"
    );
  }

  #[test]
  fn a_receiver_that_is_not_an_element_is_a_type_error_and_records_nothing() {
    // Test: calling the setter on a plain object throws a `TypeError` saying the receiver is not an element,
    // and the effects log stays empty.
    // Justification: the accessor is shared by every element through the prototype, so a plain object (or the
    // prototype itself) must not be allowed to write to the sink.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (name, message) = crate::test_world::refusal(
      super::inner_html_set(
        &plain,
        &[boa_engine::JsValue::from(boa_engine::JsString::from("x"))],
        &mut world.context,
      ),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("not an element"), "{message}");
    match crate::host::read_effects::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => std::assert!(log.effects.is_empty()),
      std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
    }
  }

  #[test]
  fn an_enforcing_document_records_a_minted_value_as_its_text() -> boa_engine::JsResult<()> {
    // Test: in a world whose document enforces Trusted Types, setting a `TrustedHTML` minted from `<b>x</b>` records
    // exactly one `InnerHtml` write of `<b>x</b>`.
    // Justification: that is the value the printed prelude passes when the page has `trustedTypes`. The effect must
    // be the text the policy minted, not the object's string form.
    let mut world = crate::test_world::enforcing_world();
    let minted = crate::test_world::trusted_html("<b>x</b>", &mut world.context)?;
    let this = boa_engine::JsValue::from(world.element.clone());
    super::inner_html_set(&this, &[minted], &mut world.context)?;
    match crate::host::read_effects::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => std::assert_eq!(
        log.effects,
        std::vec![
          typewright::domain::vectors::host::host_effect::HostEffect::html_sink_write(
            typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
            "<b>x</b>"
          )
        ]
      ),
      std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn an_enforcing_document_refuses_a_string_and_null_and_records_nothing() {
    // Test: in a world whose document enforces Trusted Types, setting the string `<b>x</b>`, or `null`, is a
    // `TypeError` naming `innerHTML` and `TrustedHTML`, and the effects log stays empty.
    // Justification: `require-trusted-types-for 'script'` with no `default` policy refuses both in a browser. A
    // host that recorded either would pass a write the page cannot make.
    for value in [
      boa_engine::JsValue::from(boa_engine::JsString::from("<b>x</b>")),
      boa_engine::JsValue::null(),
    ] {
      let mut world = crate::test_world::enforcing_world();
      let this = boa_engine::JsValue::from(world.element.clone());
      let (name, message) = crate::test_world::refusal(
        super::inner_html_set(&this, std::slice::from_ref(&value), &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(name, "TypeError", "{value:?}");
      std::assert!(
        message.contains("innerHTML") && message.contains("TrustedHTML"),
        "{value:?}: {message}"
      );
      match crate::host::read_effects::read_effects(&mut world.context) {
        std::result::Result::Ok(log) => std::assert!(log.effects.is_empty(), "{value:?}"),
        std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
      }
    }
  }
}
