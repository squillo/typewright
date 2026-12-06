//! `policy.createHTML(input, ...arguments)`: run the policy's `createHTML` rule and mint a `TrustedHTML` of what it returns.
//!
//! This follows the Trusted Types standard's "create a Trusted Type". The input is converted to a string, and the
//! rule is called with it and any further arguments, with `null` as `this`. A `null` or `undefined` result is the
//! empty string; any other result is converted to a string. The value returned is a new object with the
//! `TrustedHTML` prototype and no own property. Its text is kept in the host's `trusted_html` list, one row
//! `[object, text]` for each value minted. A script holds the value but cannot change what it stands for, and an
//! object that only looks like one (the same prototype, a copied property) is not in the list. `trusted_markup` reads
//! the text back at a sink.
//!
//! A policy made with no `createHTML` rule is a `TypeError`, and so is a receiver that is not a policy. A rule that
//! throws passes its error on. `TrustedHTML`'s stringifier has no caller in a printed program (only the sinks take
//! the value), so it is not bound (scoped by census, the design book ch15 §527).
//!
//! Revision History
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind`, and the test world at `crate::test_world` (both were in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The native `createHTML` of `TrustedTypePolicy.prototype`.
pub fn policy_create_html(
  this: &boa_engine::JsValue,
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  let policy = match this.as_object() {
    std::option::Option::Some(policy)
      if crate::bind::hidden::get(&policy, "__is_policy", context)?.to_boolean() =>
    {
      policy
    }
    _ => {
      return std::result::Result::Err(crate::host::type_error::type_error(
        "createHTML: the receiver is not a TrustedTypePolicy",
      ));
    }
  };
  let rule = crate::bind::hidden::get(&policy, "__create_html", context)?;
  let rule = rule.as_callable().ok_or_else(|| {
    crate::host::type_error::type_error("createHTML: the policy was made with no createHTML rule")
  })?;
  let input = arguments
    .first()
    .cloned()
    .unwrap_or_else(boa_engine::JsValue::undefined)
    .to_string(context)?;
  let mut call_arguments = std::vec![boa_engine::JsValue::from(input)];
  call_arguments.extend(arguments.iter().skip(1).cloned());
  let value = rule.call(&boa_engine::JsValue::null(), &call_arguments, context)?;
  let text = if value.is_null_or_undefined() {
    boa_engine::JsString::from("")
  } else {
    value.to_string(context)?
  };
  let trusted = boa_engine::JsObject::with_object_proto(context.intrinsics());
  trusted.set_prototype(std::option::Option::Some(crate::host::registry::entry(
    "TrustedHTML",
    context,
  )?));
  let minted = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "trusted_html",
    context,
  )?)?;
  let row = boa_engine::object::builtins::JsArray::from_iter(
    [
      boa_engine::JsValue::from(trusted.clone()),
      boa_engine::JsValue::from(text),
    ],
    context,
  );
  minted.push(row, context)?;
  std::result::Result::Ok(boa_engine::JsValue::from(trusted))
}

#[cfg(test)]
mod tests {
  /// A policy of the enforcing world made with `rule` as its `createHTML` (`undefined` for none).
  fn policy(
    rule: boa_engine::JsValue,
    world: &mut crate::test_world::World,
  ) -> boa_engine::JsValue {
    match crate::test_world::policy_with(rule, &mut world.context) {
      std::result::Result::Ok(policy) => policy,
      std::result::Result::Err(error) => std::panic!("policy: {error:?}"),
    }
  }

  /// A native rule from a plain function of the arguments it is called with.
  fn rule(
    function: boa_engine::native_function::NativeFunctionPointer,
    world: &mut crate::test_world::World,
  ) -> boa_engine::JsValue {
    boa_engine::JsValue::from(
      boa_engine::object::FunctionObjectBuilder::new(
        world.context.realm(),
        boa_engine::NativeFunction::from_fn_ptr(function),
      )
      .length(1)
      .build(),
    )
  }

  /// The text `markup`'s sink would record.
  fn data(
    value: &boa_engine::JsValue,
    world: &mut crate::test_world::World,
  ) -> std::string::String {
    match crate::host::trusted_markup::trusted_markup(value, "innerHTML", &mut world.context) {
      std::result::Result::Ok(std::option::Option::Some(text)) => text,
      other => std::panic!("not a minted TrustedHTML: {other:?}"),
    }
  }

  fn text(value: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(value))
  }

  #[test]
  fn the_rule_runs_on_the_input_and_what_it_returns_is_minted() -> boa_engine::JsResult<()> {
    // Test: a rule that wraps its input in brackets, called through `createHTML('<b>')`, mints a value whose text is
    // `[<b>]` and whose prototype is `TrustedHTML.prototype`; with no argument the input is the text `undefined`.
    // Justification: the policy's text is what the rule returned, not what was passed in; a host that minted the
    // input would let a policy's sanitizer be skipped, and a page could not tell.
    fn bracket(
      _this: &boa_engine::JsValue,
      arguments: &[boa_engine::JsValue],
      context: &mut boa_engine::Context,
    ) -> boa_engine::JsResult<boa_engine::JsValue> {
      let input = arguments
        .first()
        .cloned()
        .unwrap_or_else(boa_engine::JsValue::undefined)
        .to_string(context)?
        .to_std_string_escaped();
      std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
        std::format!("[{input}]"),
      )))
    }
    let mut world = crate::test_world::enforcing_world();
    let bracket = rule(bracket, &mut world);
    let policy = policy(bracket, &mut world);
    let minted = super::policy_create_html(&policy, &[text("<b>")], &mut world.context)?;
    std::assert_eq!(data(&minted, &mut world), "[<b>]");
    let prototype = crate::host::registry::entry("TrustedHTML", &mut world.context)?;
    std::assert!(
      minted
        .as_object()
        .and_then(|object| object.prototype())
        .is_some_and(|found| boa_engine::JsObject::equals(&found, &prototype))
    );
    let bare = super::policy_create_html(&policy, &[], &mut world.context)?;
    std::assert_eq!(data(&bare, &mut world), "[undefined]");
    std::result::Result::Ok(())
  }

  #[test]
  fn further_arguments_reach_the_rule() -> boa_engine::JsResult<()> {
    // Test: a rule that returns how many arguments it got, called through `createHTML('a', 1, 2)`, mints `3`.
    // Justification: the standard passes the rest of the arguments to the rule, and a policy may read them; a host
    // that dropped them would give such a policy a different input than a browser does.
    fn count(
      _this: &boa_engine::JsValue,
      arguments: &[boa_engine::JsValue],
      _context: &mut boa_engine::Context,
    ) -> boa_engine::JsResult<boa_engine::JsValue> {
      std::result::Result::Ok(boa_engine::JsValue::from(boa_engine::JsString::from(
        arguments.len().to_string(),
      )))
    }
    let mut world = crate::test_world::enforcing_world();
    let count = rule(count, &mut world);
    let policy = policy(count, &mut world);
    let minted = super::policy_create_html(
      &policy,
      &[
        text("a"),
        boa_engine::JsValue::from(1),
        boa_engine::JsValue::from(2),
      ],
      &mut world.context,
    )?;
    std::assert_eq!(data(&minted, &mut world), "3");
    std::result::Result::Ok(())
  }

  #[test]
  fn a_null_or_undefined_result_is_the_empty_text() -> boa_engine::JsResult<()> {
    // Test: a rule returning `null` and a rule returning `undefined` each mint a value whose text is empty.
    // Justification: the standard says so; a host that converted `null` would put the text `null` in the page.
    fn null(
      _this: &boa_engine::JsValue,
      _arguments: &[boa_engine::JsValue],
      _context: &mut boa_engine::Context,
    ) -> boa_engine::JsResult<boa_engine::JsValue> {
      std::result::Result::Ok(boa_engine::JsValue::null())
    }
    fn undefined(
      _this: &boa_engine::JsValue,
      _arguments: &[boa_engine::JsValue],
      _context: &mut boa_engine::Context,
    ) -> boa_engine::JsResult<boa_engine::JsValue> {
      std::result::Result::Ok(boa_engine::JsValue::undefined())
    }
    let mut world = crate::test_world::enforcing_world();
    for function in [
      null as boa_engine::native_function::NativeFunctionPointer,
      undefined,
    ] {
      let function = rule(function, &mut world);
      let policy = policy(function, &mut world);
      let minted = super::policy_create_html(&policy, &[text("x")], &mut world.context)?;
      std::assert_eq!(data(&minted, &mut world), "");
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_policy_with_no_rule_a_receiver_that_is_not_a_policy_and_a_throwing_rule_are_refused() {
    // Test: `createHTML` on a policy made with no rule is a `TypeError` naming the missing rule; on a plain object
    // it is a `TypeError` naming the policy type; a rule that throws a `RangeError` passes it on.
    // Justification: each is a call a browser refuses, and a refused call must not mint a value a sink accepts.
    fn throws(
      _this: &boa_engine::JsValue,
      _arguments: &[boa_engine::JsValue],
      _context: &mut boa_engine::Context,
    ) -> boa_engine::JsResult<boa_engine::JsValue> {
      std::result::Result::Err(boa_engine::JsError::from(
        boa_engine::JsNativeError::range().with_message("the rule refused"),
      ))
    }
    let mut world = crate::test_world::enforcing_world();
    let bare = policy(boa_engine::JsValue::undefined(), &mut world);
    let (error, message) = crate::test_world::refusal(
      super::policy_create_html(&bare, &[text("x")], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(error, "TypeError");
    std::assert!(message.contains("no createHTML rule"), "{message}");
    let plain = boa_engine::JsValue::from(boa_engine::JsObject::with_null_proto());
    let (error, message) = crate::test_world::refusal(
      super::policy_create_html(&plain, &[text("x")], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(error, "TypeError");
    std::assert!(message.contains("TrustedTypePolicy"), "{message}");
    let throws = rule(throws, &mut world);
    let throwing = policy(throws, &mut world);
    let (error, message) = crate::test_world::refusal(
      super::policy_create_html(&throwing, &[text("x")], &mut world.context),
      &mut world.context,
    );
    std::assert_eq!(error, "RangeError");
    std::assert!(message.contains("the rule refused"), "{message}");
  }
}
