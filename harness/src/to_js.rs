//! `to_js`: a kickoff argument (JSON) as a Boa value.
//!
//! THE CONVERSION RULE every executor shares (the core's `Kickoff` docs): an object's members are created
//! in `json_member_order`'s order (ascending key bytes) at every depth, never in `serde_json::Map`
//! iteration order, which depends on a cargo feature. Arrays keep their element order.
//!
//! Revision History
//! - 2026-10-23T15:00:47Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The JavaScript value JSON `value` names.
pub fn to_js(
  value: &serde_json::Value,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsValue> {
  match value {
    serde_json::Value::Null => std::result::Result::Ok(boa_engine::JsValue::null()),
    serde_json::Value::Bool(flag) => std::result::Result::Ok(boa_engine::JsValue::from(*flag)),
    serde_json::Value::Number(number) => std::result::Result::Ok(boa_engine::JsValue::from(
      number.as_f64().unwrap_or(f64::NAN),
    )),
    serde_json::Value::String(text) => std::result::Result::Ok(boa_engine::JsValue::from(
      boa_engine::JsString::from(text.as_str()),
    )),
    serde_json::Value::Array(items) => {
      let converted = items
        .iter()
        .map(|item| to_js(item, context))
        .collect::<boa_engine::JsResult<std::vec::Vec<boa_engine::JsValue>>>()?;
      std::result::Result::Ok(boa_engine::JsValue::from(
        boa_engine::object::builtins::JsArray::from_iter(converted, context),
      ))
    }
    serde_json::Value::Object(members) => {
      let object = boa_engine::JsObject::with_object_proto(context.intrinsics());
      for (key, member) in
        typewright::domain::vectors::json_member_order::json_member_order(members)
      {
        let converted = to_js(member, context)?;
        object.create_data_property_or_throw(
          boa_engine::JsString::from(key),
          converted,
          context,
        )?;
      }
      std::result::Result::Ok(boa_engine::JsValue::from(object))
    }
  }
}
