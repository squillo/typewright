//! `element.insertAdjacentHTML(position, text)`: the HTML sink with a position, RECORDED and never parsed.
//!
//! Both arguments are required (a missing one is a `TypeError`, as WebIDL has it) and converted to strings
//! before either is checked. The position is matched ASCII case-insensitively against the four the DOM
//! defines; anything else is a `SyntaxError` listing them. `beforebegin` and `afterend` need a parent that is
//! an element, so on a detached element or the root they are refused (the DOM's `NoModificationAllowedError`;
//! Boa has no `DOMException`, so the message carries the name), because a host that recorded them would pass
//! a call a browser throws on. The markup is appended to the effects log verbatim with its normalized
//! position; the element's children are NOT changed.
//!
//! A document that enforces Trusted Types takes the text of a `TrustedHTML` its policies minted and refuses
//! anything else with a `TypeError` (`trusted_markup`). The standard makes that the method's first step, so it
//! comes after the two arguments are converted and before the position is checked.
//!
//! Revision History
//! - 2026-10-24T21:05:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-25T11:20:00Z @AI(typewright-v1 P1): the second argument is converted directly; its own "needed 2"
//!   check was dead (the first call refuses fewer than two), which made mutant `H10` equivalent. No behaviour
//!   changed.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): the markup goes through `trusted_markup` before the position is checked, so an enforcing document records a minted text and refuses a string; two tests for it.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `insertAdjacentHTML`.
pub fn insert_adjacent_html(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let element = crate::bind::this_object::this_object(this, "insertAdjacentHTML")?;
  crate::dom::attributes_of::attributes_of(&element, "insertAdjacentHTML", context)?;
  let position_text = crate::host::required_string::required_string(
    arguments,
    0,
    2,
    "Element",
    "insertAdjacentHTML",
    context,
  )?;
  // The call above already refused fewer than two arguments, so index 1 exists; asking `required_string` again
  // would repeat a check that can never differ (the mutation gate's `H10` was exactly that, equivalent).
  let markup = match crate::host::trusted_markup::trusted_markup(
    &arguments[1],
    "insertAdjacentHTML",
    context,
  )? {
    std::option::Option::Some(minted) => minted,
    std::option::Option::None => arguments[1].to_string(context)?.to_std_string_escaped(),
  };
  let position =
    typewright::domain::vectors::host::adjacent_position::AdjacentPosition::from_js_name(
      &position_text,
    )
    .ok_or_else(|| {
      boa_engine::JsError::from(boa_engine::JsNativeError::syntax().with_message(std::format!(
        "insertAdjacentHTML: the value provided ('{position_text}') is not one of 'beforebegin', 'afterbegin', 'beforeend', or 'afterend'"
      )))
    })?;
  let outside = std::matches!(
    position,
    typewright::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeBegin
      | typewright::domain::vectors::host::adjacent_position::AdjacentPosition::AfterEnd
  );
  if outside && !has_element_parent(&element, context) {
    return std::result::Result::Err(boa_engine::JsError::from(
      boa_engine::JsNativeError::error().with_message(std::format!(
        "NoModificationAllowedError: insertAdjacentHTML('{}'): the element has no parent element to insert beside",
        position.js_name()
      )),
    ));
  }
  crate::host::record_html_sink::record_html_sink(
    typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InsertAdjacentHtml,
    std::option::Option::Some(position),
    &markup,
    context,
  )?;
  std::result::Result::Ok(boa_engine::JsValue::undefined())
}

/// Whether `element`'s parent is an element (not null, and not the document, which has no tag).
fn has_element_parent(element: &boa_engine::JsObject, context: &mut boa_engine::Context) -> bool {
  crate::bind::hidden::get_object(element, "__parent", context)
    .is_some_and(|parent| crate::bind::hidden::get_string(&parent, "__tag", context).is_some())
}

#[cfg(test)]
mod tests {
  fn text(value: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(value))
  }

  #[test]
  fn a_position_that_is_not_one_of_the_four_is_a_syntax_error_listing_them() {
    // Test: `'sideways'`, the empty string and a padded `' afterend'` each throw a `SyntaxError` that quotes
    // the value and lists the four positions, and record nothing.
    // Justification: the DOM refuses any other word; the typed node cannot build one, so only a direct call
    // can pin it. A lenient match (trim, prefix) would accept a call a browser rejects.
    for bad in ["sideways", "", " afterend"] {
      let mut world = crate::test_world::world();
      let this = boa_engine::JsValue::from(world.element.clone());
      let (name, message) = crate::test_world::refusal(
        super::insert_adjacent_html(&this, &[text(bad), text("x")], &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(name, "SyntaxError", "{bad:?}");
      std::assert!(
        message.contains(&std::format!("('{bad}')")),
        "{bad:?}: {message}"
      );
      for word in ["beforebegin", "afterbegin", "beforeend", "afterend"] {
        std::assert!(message.contains(word), "{bad:?}: {message}");
      }
      match crate::host::read_effects::read_effects(&mut world.context) {
        std::result::Result::Ok(log) => std::assert!(log.effects.is_empty(), "{bad:?}"),
        std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
      }
    }
  }

  #[test]
  fn a_missing_argument_is_a_type_error_naming_the_count() {
    // Test: zero and one argument each throw a `TypeError` that says two arguments are required.
    // Justification: WebIDL requires both; treating a missing markup as the string "undefined" would record
    // a write the page never made.
    for arguments in [std::vec![], std::vec![text("afterend")]] {
      let mut world = crate::test_world::world();
      let this = boa_engine::JsValue::from(world.element.clone());
      let (name, message) = crate::test_world::refusal(
        super::insert_adjacent_html(&this, &arguments, &mut world.context),
        &mut world.context,
      );
      std::assert_eq!(name, "TypeError");
      std::assert!(message.contains("2 arguments required"), "{message}");
    }
  }

  #[test]
  fn the_position_is_matched_ignoring_ascii_case_and_recorded_normalized() {
    // Test: `'BeforeEnd'` records the `BeforeEnd` position and the markup unchanged.
    // Justification: the standard matches the four words ASCII case-insensitively; the log holds the
    // normalized position, so a vector asserts one spelling.
    let mut world = crate::test_world::world();
    let this = boa_engine::JsValue::from(world.element.clone());
    if let std::result::Result::Err(error) = super::insert_adjacent_html(
      &this,
      &[text("BeforeEnd"), text("<u>z</u>")],
      &mut world.context,
    ) {
      std::panic!("refused: {error:?}");
    }
    match crate::host::read_effects::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => std::assert_eq!(
        log.effects,
        std::vec![
          typewright::domain::vectors::host::host_effect::HostEffect::html_sink_write_with_position(
            typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InsertAdjacentHtml,
            std::option::Option::Some(
              typewright::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeEnd
            ),
            "<u>z</u>",
          )
        ]
      ),
      std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
    }
  }

  #[test]
  fn the_root_element_has_no_parent_element_so_beforebegin_is_refused_on_it() {
    // Test: `beforebegin` on `document.documentElement` (whose parent is the document, not an element)
    // throws, while the same call on the body (whose parent is `html`) records.
    // Justification: the DOM's rule is "parent is null or a Document"; the test element sits under the body,
    // so it cannot show the Document half of the rule, but the root can.
    let mut world = crate::test_world::world();
    let document = match crate::dom::protos::entry("document", &mut world.context) {
      std::result::Result::Ok(document) => document,
      std::result::Result::Err(error) => std::panic!("document: {error:?}"),
    };
    let read = |key: &str, context: &mut boa_engine::Context| match document
      .get(boa_engine::JsString::from(key), context)
    {
      std::result::Result::Ok(value) => match value.as_object() {
        std::option::Option::Some(object) => object,
        std::option::Option::None => std::panic!("{key} is not an object"),
      },
      std::result::Result::Err(error) => std::panic!("{key}: {error:?}"),
    };
    let root = boa_engine::JsValue::from(read("documentElement", &mut world.context));
    let (_, message) = crate::test_world::refusal(
      super::insert_adjacent_html(&root, &[text("beforebegin"), text("x")], &mut world.context),
      &mut world.context,
    );
    std::assert!(message.contains("NoModificationAllowedError"), "{message}");
    let body = boa_engine::JsValue::from(read("body", &mut world.context));
    std::assert!(
      super::insert_adjacent_html(&body, &[text("beforebegin"), text("x")], &mut world.context)
        .is_ok()
    );
  }

  #[test]
  fn a_receiver_that_is_not_an_element_is_a_type_error() {
    // Test: on a plain object the native throws a `TypeError` saying the receiver is not an element.
    // Justification: the method lives on the shared prototype, so a borrowed call on another object must
    // not reach the sink.
    let mut world = crate::test_world::world();
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (name, message) = crate::test_world::refusal(
      super::insert_adjacent_html(&plain, &[text("afterend"), text("x")], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(name, "TypeError");
    std::assert!(message.contains("not an element"), "{message}");
  }

  #[test]
  fn an_enforcing_document_records_a_minted_value_as_its_text() -> boa_engine::JsResult<()> {
    // Test: in a world whose document enforces Trusted Types, `insertAdjacentHTML('beforeend', minted)` with a
    // `TrustedHTML` minted from `<i>y</i>` records one write at `beforeend` of `<i>y</i>`.
    // Justification: that is the value the printed prelude passes when the page has `trustedTypes`; the effect must
    // be the text the policy minted, at the position given.
    let mut world = crate::test_world::enforcing_world();
    let minted = crate::test_world::trusted_html("<i>y</i>", &mut world.context)?;
    let this = boa_engine::JsValue::from(world.element.clone());
    super::insert_adjacent_html(&this, &[text("beforeend"), minted], &mut world.context)?;
    match crate::host::read_effects::read_effects(&mut world.context) {
      std::result::Result::Ok(log) => std::assert_eq!(
        log.effects,
        std::vec![
          typewright::domain::vectors::host::host_effect::HostEffect::html_sink_write_with_position(
            typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::InsertAdjacentHtml,
            std::option::Option::Some(
              typewright::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeEnd
            ),
            "<i>y</i>"
          )
        ]
      ),
      std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn an_enforcing_document_refuses_a_string_before_it_checks_the_position() {
    // Test: in a world whose document enforces Trusted Types, a string at `beforeend`, and a string at the bad
    // position `sideways`, are each a `TypeError` naming `insertAdjacentHTML` and `TrustedHTML`, and record nothing.
    // Justification: a browser refuses the string as the method's first step, so even a bad position reports the
    // Trusted Types refusal and not the `SyntaxError`. A host that checked in the other order would report a
    // different failure than the page does.
    for position in ["beforeend", "sideways"] {
      let mut world = crate::test_world::enforcing_world();
      let this = boa_engine::JsValue::from(world.element.clone());
      let (name, message) = crate::test_world::refusal(
        super::insert_adjacent_html(
          &this,
          &[text(position), text("<i>y</i>")],
          &mut world.context,
        ),
        &mut world.context,
      );
      std::assert_eq!(name, "TypeError", "{position}");
      std::assert!(
        message.contains("insertAdjacentHTML") && message.contains("TrustedHTML"),
        "{position}: {message}"
      );
      match crate::host::read_effects::read_effects(&mut world.context) {
        std::result::Result::Ok(log) => std::assert!(log.effects.is_empty(), "{position}"),
        std::result::Result::Err(error) => std::panic!("read_effects: {error:?}"),
      }
    }
  }
}
