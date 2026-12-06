//! `json_expr`: a JSON value as the model expression that evaluates to it.
//!
//! `null`, booleans and strings become their literals (a string through the one encoder when printed), an
//! array becomes an array literal, and an object becomes an object literal built by `Expr::object`, so a
//! `__proto__` key is refused exactly as it is everywhere else. The rules the conversion adds:
//!
//! - KEY ORDER. A JSON object is unordered and the model's object is an ordered list, so members are
//!   written ascending by key bytes (`domain::vectors::json_member_order`), whatever order the map
//!   iterates in. The same value always prints the same bytes.
//! - EXACT NUMBERS. A JavaScript number is an `f64`. An integer that an `f64` cannot hold exactly is
//!   REFUSED (`PrintError::JsonNumberNotExact`), never rounded: a rounded identifier or amount is a
//!   different value that still looks like a number. A JSON number with a fraction or an exponent was
//!   already read into an `f64` by the JSON parser, so what it lost there cannot be seen here.
//! - DEPTH. A value nested deeper than `JSON_DEPTH_LIMIT` is refused (`PrintError::JsonTooDeep`), so
//!   neither this walk nor the printer's can exhaust the stack on a hostile value.
//!
//! Revision History
//! - 2026-11-15T04:40:00Z @AI(typewright-v1 TW-11 S1, L13): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The deepest nesting the converter walks; a scalar at the top is depth zero.
pub const JSON_DEPTH_LIMIT: usize = 64;

/// The expression that evaluates to `value`, or why there is none.
///
/// ```
/// let value: serde_json::Value = serde_json::json!({"b": [1, true], "a": null});
/// let built = typewright::domain::ts_module::json_expr::json_expr(&value)?;
/// std::assert!(std::matches!(
///   built,
///   typewright::domain::ts_module::expr::Expr::Object(_)
/// ));
/// # std::result::Result::<(), typewright::error::print_error::PrintError>::Ok(())
/// ```
pub fn json_expr(
  value: &serde_json::Value,
) -> std::result::Result<crate::domain::ts_module::expr::Expr, crate::error::print_error::PrintError>
{
  convert(value, 0)
}

/// `value`, found `depth` levels below the top.
fn convert(
  value: &serde_json::Value,
  depth: usize,
) -> std::result::Result<crate::domain::ts_module::expr::Expr, crate::error::print_error::PrintError>
{
  if depth > JSON_DEPTH_LIMIT {
    return std::result::Result::Err(crate::error::print_error::PrintError::JsonTooDeep {
      limit: JSON_DEPTH_LIMIT,
    });
  }
  match value {
    serde_json::Value::Null => {
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::null())
    }
    serde_json::Value::Bool(flag) => {
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::boolean(*flag))
    }
    serde_json::Value::String(text) => {
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::string(text))
    }
    serde_json::Value::Number(number) => exact(number),
    serde_json::Value::Array(items) => {
      let converted = items
        .iter()
        .map(|item| convert(item, depth + 1))
        .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::array(converted))
    }
    serde_json::Value::Object(members) => {
      let ordered = crate::domain::vectors::json_member_order::json_member_order(members);
      let mut entries = std::vec::Vec::with_capacity(ordered.len());
      for (key, member) in ordered {
        entries.push((key, convert(member, depth + 1)?));
      }
      crate::domain::ts_module::expr::Expr::object(entries)
    }
  }
}

/// The number literal for `number`, refused when it is an integer an `f64` cannot hold exactly.
fn exact(
  number: &serde_json::Number,
) -> std::result::Result<crate::domain::ts_module::expr::Expr, crate::error::print_error::PrintError>
{
  let integer = match (number.as_i64(), number.as_u64()) {
    (std::option::Option::Some(signed), _) => std::option::Option::Some(i128::from(signed)),
    (_, std::option::Option::Some(unsigned)) => std::option::Option::Some(i128::from(unsigned)),
    _ => std::option::Option::None,
  };
  match (integer, number.as_f64()) {
    (std::option::Option::Some(whole), std::option::Option::Some(float))
      if float as i128 == whole =>
    {
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::number(float))
    }
    (std::option::Option::None, std::option::Option::Some(float)) => {
      std::result::Result::Ok(crate::domain::ts_module::expr::Expr::number(float))
    }
    _ => std::result::Result::Err(crate::error::print_error::PrintError::JsonNumberNotExact {
      digits: number.to_string(),
    }),
  }
}

#[cfg(test)]
mod tests {
  fn printed(value: &serde_json::Value) -> std::string::String {
    let built = match super::json_expr(value) {
      std::result::Result::Ok(built) => built,
      std::result::Result::Err(refusal) => std::panic!("{value}: {refusal}"),
    };
    let module = crate::domain::ts_module::module::TsModule::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![crate::domain::ts_module::stmt::Stmt::Return(
        std::option::Option::Some(built)
      )],
    );
    std::string::String::from(crate::domain::compile_native::compile_native(&module).js())
  }

  #[test]
  fn every_kind_of_value_prints_as_its_literal() {
    // Test: null, both booleans, a string holding a script close tag, an integer, a negative fraction,
    // an empty and a nested array, and an empty and a nested object print the pinned bytes.
    // Justification: these are the six JSON kinds; the string shows the one encoder is still the only
    // way text reaches the output.
    let value =
      serde_json::json!([null, true, false, "</script>", 7, -1.5, [], [[1]], {}, {"k": {"n": 1}}]);
    std::assert_eq!(
      printed(&value),
      "(function () {\n  return [null, true, false, '\\u003c/script>', 7, -1.5, [], [[1]], {}, { k: { n: 1 } }];\n})();\n"
    );
  }

  #[test]
  fn members_print_in_key_order_whatever_the_map_holds() {
    // Test: keys inserted as b, a, 10, 2 print as 10, 2, a, b.
    // Justification: a JSON object is unordered; the bytes must not depend on the map's iteration order,
    // which differs between builds of serde_json.
    let mut members = serde_json::Map::new();
    for (key, number) in [("b", 1), ("a", 2), ("10", 3), ("2", 4)] {
      members.insert(
        std::string::String::from(key),
        serde_json::Value::from(number),
      );
    }
    std::assert_eq!(
      printed(&serde_json::Value::Object(members)),
      "(function () {\n  return { '10': 3, '2': 4, a: 2, b: 1 };\n})();\n"
    );
  }

  #[test]
  fn an_integer_an_f64_cannot_hold_is_refused_and_one_it_can_is_not() {
    // Test: 2^53 and -(2^53) convert; 2^53 + 1, i64::MAX and u64::MAX are refused with their digits;
    // 2^60, which an f64 holds exactly, converts.
    // Justification: a rounded integer is a different value that still looks right. The rule is the
    // round trip through f64, not a fixed bound, so every exactly representable integer is accepted.
    for exact in [9_007_199_254_740_992_i64, -9_007_199_254_740_992, 1 << 60] {
      std::assert!(
        super::json_expr(&serde_json::Value::from(exact)).is_ok(),
        "{exact}"
      );
    }
    for (value, digits) in [
      (
        serde_json::Value::from(9_007_199_254_740_993_i64),
        "9007199254740993",
      ),
      (serde_json::Value::from(i64::MAX), "9223372036854775807"),
      (serde_json::Value::from(u64::MAX), "18446744073709551615"),
    ] {
      std::assert_eq!(
        super::json_expr(&value),
        std::result::Result::Err(crate::error::print_error::PrintError::JsonNumberNotExact {
          digits: std::string::String::from(digits),
        })
      );
    }
  }

  #[test]
  fn a_proto_key_is_refused_wherever_it_nests() {
    // Test: `__proto__` at the top and inside an array inside an object is `PrintError::ProtoKey`, with
    // the entry index in key order.
    // Justification: a non-computed `__proto__` key sets the prototype; the conversion must not be a
    // way around the one rule `Expr::object` applies.
    let top = serde_json::json!({"a": 1, "__proto__": {}});
    std::assert_eq!(
      super::json_expr(&top),
      std::result::Result::Err(crate::error::print_error::PrintError::ProtoKey { entry: 0 })
    );
    let nested = serde_json::json!({"a": [{"z": 1, "__proto__": 2}]});
    std::assert_eq!(
      super::json_expr(&nested),
      std::result::Result::Err(crate::error::print_error::PrintError::ProtoKey { entry: 0 })
    );
  }

  #[test]
  fn a_value_at_the_depth_limit_converts_and_one_level_deeper_is_refused() {
    // Test: a scalar under exactly `JSON_DEPTH_LIMIT` arrays converts; under one more it is `JsonTooDeep`.
    // Justification: the bound exists so a hostile value cannot exhaust the stack; an off-by-one either
    // way would refuse a legal value or walk one level too far.
    let nest = |levels: usize| {
      (0..levels).fold(serde_json::Value::Null, |inner, _| {
        serde_json::Value::Array(std::vec![inner])
      })
    };
    std::assert!(super::json_expr(&nest(super::JSON_DEPTH_LIMIT)).is_ok());
    let keyed = |levels: usize| {
      (0..levels).fold(
        serde_json::Value::Null,
        |inner, _| serde_json::json!({ "k": inner }),
      )
    };
    std::assert!(super::json_expr(&keyed(super::JSON_DEPTH_LIMIT)).is_ok());
    let too_deep = super::json_expr(&keyed(super::JSON_DEPTH_LIMIT + 1));
    std::assert!(
      std::matches!(
        too_deep,
        std::result::Result::Err(crate::error::print_error::PrintError::JsonTooDeep { .. })
      ),
      "{too_deep:?}"
    );
    let refusal = crate::error::print_error::PrintError::JsonTooDeep {
      limit: super::JSON_DEPTH_LIMIT,
    };
    std::assert!(refusal.to_string().contains("64"), "{refusal}");
    std::assert_eq!(
      super::json_expr(&nest(super::JSON_DEPTH_LIMIT + 1)),
      std::result::Result::Err(crate::error::print_error::PrintError::JsonTooDeep {
        limit: super::JSON_DEPTH_LIMIT,
      })
    );
  }
}
