//! `DataTrace`: Rust types traced through their own serde impls, lowered into the data model.
//!
//! Revision History
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Visit a nested named type once per decoder trace.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Rust types traced so far, read from their `Deserialize` impls.
///
/// Trace the root type and every enum it holds, then take the declarations:
///
/// ```
/// #[derive(serde::Deserialize)]
/// struct Run {
///   id: std::string::String,
///   state: State,
/// }
///
/// #[derive(serde::Deserialize)]
/// enum State {
///   Idle,
///   Failed { reason: std::option::Option<std::string::String> },
/// }
///
/// let decls = typewright::rust::serde_trace::data_trace::DataTrace::of::<Run>()?
///   .and::<State>()?
///   .decls()?;
/// std::assert_eq!(decls.len(), 2);
/// # std::result::Result::Ok::<(), typewright::error::serde_trace_error::SerdeTraceError>(())
/// ```
pub struct DataTrace {
  /// serde-reflection's tracer, set to read a type as serde_json does (human-readable).
  tracer: serde_reflection::Tracer,
  visited: std::collections::HashSet<std::any::TypeId>,
}

impl DataTrace {
  /// A trace of `T`, the first type.
  pub fn of<T>() -> std::result::Result<DataTrace, crate::error::serde_trace_error::SerdeTraceError>
  where
    T: serde::de::DeserializeOwned,
  {
    DataTrace {
      visited: std::collections::HashSet::new(),
      tracer: serde_reflection::Tracer::new(
        serde_reflection::TracerConfig::default().is_human_readable(true),
      ),
    }
    .and::<T>()
  }

  /// The trace with `T` added. If `T` is an enum, every variant is traced; an enum that `T` only holds is traced
  /// one variant at a time, so add it too, or `decls` refuses it.
  pub fn and<T>(
    mut self,
  ) -> std::result::Result<DataTrace, crate::error::serde_trace_error::SerdeTraceError>
  where
    T: serde::de::DeserializeOwned,
  {
    self.tracer.trace_simple_type::<T>().map_err(|refusal| {
      crate::error::serde_trace_error::SerdeTraceError::Trace {
        reason: refusal.to_string(),
      }
    })?;
    std::result::Result::Ok(self)
  }

  /// Trace a named field and its children once, including recursive schemas.
  pub(crate) fn named<T: crate::rust::serde_trace::schema::Schema>(
    mut self,
  ) -> Result<
    crate::rust::serde_trace::data_trace::DataTrace,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    if self.visited.insert(std::any::TypeId::of::<T>()) {
      T::trace_fields(self.and::<T>()?)
    } else {
      Ok(self)
    }
  }

  /// One declaration for each struct and enum traced, ordered by name. Refused when an enum was not traced in full,
  /// or when any type holds a form the data model has no variant for.
  pub fn decls(
    self,
  ) -> std::result::Result<
    std::vec::Vec<crate::domain::data_model::data_decl::DataDecl>,
    crate::error::serde_trace_error::SerdeTraceError,
  > {
    let registry = self.tracer.registry().map_err(|refusal| {
      crate::error::serde_trace_error::SerdeTraceError::Trace {
        reason: refusal.to_string(),
      }
    })?;
    registry
      .iter()
      .map(|(name, container)| {
        crate::rust::serde_trace::lower_container::lower_container(name, container)
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  // Each test type derives `Serialize` too, so a test can pin what serde_json writes for it next to what is
  // declared (or refused) for it.
  #[derive(serde::Serialize, serde::Deserialize)]
  #[serde(rename_all = "camelCase")]
  struct Run {
    run_id: std::string::String,
    attempts: u32,
    note: std::option::Option<std::string::String>,
    tags: std::vec::Vec<std::string::String>,
    scores: std::collections::BTreeMap<std::string::String, f64>,
    state: State,
    #[serde(rename = "type")]
    kind: Kind,
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  enum State {
    Idle,
    #[serde(rename = "custom")]
    Custom(std::string::String),
    Failed {
      reason: std::option::Option<std::string::String>,
      at: u64,
    },
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  struct Kind(std::string::String);

  fn printed(
    decls: std::vec::Vec<crate::domain::data_model::data_decl::DataDecl>,
  ) -> std::result::Result<std::string::String, crate::error::data_model_error::DataModelError> {
    let items = decls
      .iter()
      .map(crate::domain::data_model::data_decl::DataDecl::module_item)
      .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
    let module = crate::domain::ts_module::module::TsModule::module(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      items,
    );
    std::result::Result::Ok(std::string::String::from(
      crate::domain::compile_native::compile_native(&module).ts(),
    ))
  }

  fn wire<T: serde::Serialize>(value: &T) -> std::string::String {
    serde_json::to_string(value).unwrap()
  }

  #[test]
  fn a_traced_struct_and_its_enum_print_as_serde_json_writes_them() {
    // Test: `Run`, the enum `State` it holds and the newtype `Kind`, traced, print as the pinned TypeScript; and
    // serde_json writes a `Run` and each `State` with exactly those keys and shapes.
    // Justification: the names come from serde (`rename_all`, `rename` on a field and on a variant), the variants
    // keep declaration order, and the shapes are serde_json's: `null` for `None`, an array, an object of numbers,
    // the newtype's wrapped value, and external tagging. The JSON pins show the declaration is the wire's.
    let decls = super::DataTrace::of::<Run>()
      .and_then(super::DataTrace::and::<State>)
      .and_then(super::DataTrace::decls);
    std::assert_eq!(
      decls.map(|decls| printed(decls).unwrap()),
      std::result::Result::Ok(std::string::String::from(
        "export type Kind = string;\nexport interface Run {\n  runId: string;\n  attempts: number;\n  note: string | null;\n  tags: string[];\n  scores: Record< string, number>;\n  state: State;\n  type: Kind;\n}\nexport type State = 'Idle' | { custom: string } | { Failed: { reason: string | null; at: number } };\n"
      ))
    );
    let run = Run {
      run_id: std::string::String::from("r1"),
      attempts: 2,
      note: std::option::Option::None,
      tags: std::vec![std::string::String::from("a")],
      scores: std::collections::BTreeMap::from([(std::string::String::from("x"), 1.5)]),
      state: State::Failed {
        reason: std::option::Option::None,
        at: 3,
      },
      kind: Kind(std::string::String::from("k")),
    };
    std::assert_eq!(
      wire(&run),
      r#"{"runId":"r1","attempts":2,"note":null,"tags":["a"],"scores":{"x":1.5},"state":{"Failed":{"reason":null,"at":3}},"type":"k"}"#
    );
    std::assert_eq!(wire(&State::Idle), r#""Idle""#);
    std::assert_eq!(
      wire(&State::Custom(std::string::String::from("c"))),
      r#"{"custom":"c"}"#
    );
  }

  #[test]
  fn an_enum_held_but_not_traced_is_refused() {
    // Test: tracing `Run` alone, which holds `State`, is refused by `decls`, naming `State`.
    // Justification: a struct's trace reaches one variant of an enum it holds; declaring the enum from what was seen
    // would drop variants the wire carries.
    let refused = super::DataTrace::of::<Run>().and_then(super::DataTrace::decls);
    std::assert!(std::matches!(
      &refused,
      std::result::Result::Err(crate::error::serde_trace_error::SerdeTraceError::Trace { reason })
        if reason.contains("State")
    ));
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  #[serde(untagged)]
  enum Untagged {
    A(u8),
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  #[serde(tag = "kind")]
  enum Internal {
    A { x: u8 },
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  #[serde(tag = "t", content = "c")]
  enum Adjacent {
    A(u8),
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  struct Flattened {
    id: u8,
    #[serde(flatten)]
    rest: Inner,
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  struct Inner {
    x: u8,
  }

  fn is_trace<T>(
    refused: std::result::Result<T, crate::error::serde_trace_error::SerdeTraceError>,
  ) -> bool {
    std::matches!(
      refused,
      std::result::Result::Err(crate::error::serde_trace_error::SerdeTraceError::Trace { .. })
    )
  }

  #[test]
  fn a_tagging_other_than_external_and_flatten_are_refused_by_the_trace() {
    // Test: an untagged, an internally tagged and an adjacently tagged enum, and a struct with a `flatten` field,
    // are each refused as `Trace`; the JSON pins show the shape each writes.
    // Justification: none of those shapes is the one enum rule (`'Unit' | { Tag: T }`) or a record of its own
    // fields, so declaring one as if it were would type the wire wrongly.
    std::assert_eq!(wire(&Untagged::A(1)), "1");
    std::assert_eq!(wire(&Internal::A { x: 1 }), r#"{"kind":"A","x":1}"#);
    std::assert_eq!(wire(&Adjacent::A(1)), r#"{"t":"A","c":1}"#);
    std::assert_eq!(
      wire(&Flattened {
        id: 1,
        rest: Inner { x: 2 }
      }),
      r#"{"id":1,"x":2}"#
    );
    std::assert!(is_trace(
      super::DataTrace::of::<Untagged>().and_then(super::DataTrace::decls)
    ));
    std::assert!(is_trace(
      super::DataTrace::of::<Internal>().and_then(super::DataTrace::decls)
    ));
    std::assert!(is_trace(
      super::DataTrace::of::<Adjacent>().and_then(super::DataTrace::decls)
    ));
    std::assert!(is_trace(
      super::DataTrace::of::<Flattened>().and_then(super::DataTrace::decls)
    ));
  }

  #[derive(serde::Serialize, serde::Deserialize)]
  struct Wide {
    id: u128,
  }

  #[test]
  fn a_traced_form_the_model_has_no_variant_for_is_refused_at_lowering() {
    // Test: a struct with a `u128` field traces, and `decls` refuses it as `Unsupported`, naming `Wide`.
    // Justification: the trace succeeds for every form serde knows; the refusal is the model's, made at lowering.
    std::assert_eq!(wire(&Wide { id: 1 }), r#"{"id":1}"#);
    std::assert_eq!(
      super::DataTrace::of::<Wide>()
        .and_then(super::DataTrace::decls)
        .map(|decls| decls.len()),
      std::result::Result::Err(
        crate::error::serde_trace_error::SerdeTraceError::Unsupported {
          container: std::string::String::from("Wide"),
          form: "u128",
        }
      )
    );
  }
}
