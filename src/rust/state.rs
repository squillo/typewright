//! `State<S>`: the marker of a state record, an object whose closed set of typed fields a script reads and writes in
//! place (G21).
//!
//! The owner's keyed-record rulings ("Typed key, no guard", "Object type", "Read and write") and the write contract
//! ("All three") give a record with a closed key set, every value one type `T`, typed reads and writes. A state
//! record extends them from one value type to one per field: `state_record!` declares the fields in Rust, each a
//! marker (`TsString`, `Nullable<TsString>`, `TimeoutId`, `Nullable<Data<R>>`, ...), `Block::state` builds it from an
//! object literal that gives every field, `places()` hands out one `StateField` per field, read typed exactly with no
//! guard (every field holds a value from construction and nothing removes one) and written in place by
//! `Block::set_field` (`state.count = value;`, the value of the field's type exactly, or a bare `null` where the field
//! is `P | null`). Its spelling is the object type of the fields (`StateShape`), so it can be an arrow's parameter, and
//! a `Var` of it can be passed to one.
//!
//! A narrowing is never invalidated by a write: a guard narrows a declared name only (`guard_not_null` takes a
//! `Var`), so a field read is narrowed by binding it to a `const` first, and a later write of the field changes the
//! object, not the `const`.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW. `State`, its `Ty` and `NonNull`, and `places`; `Block::state` and `Block::set_field` in `state/`.
//! - 2026-12-14T14:02:42Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): the test declaration `Liar` implements the now sealed `StateDecl`'s seal by hand, appended last in the tests, as a bypass through `__private` would; `a_hand_written_declaration_that_disagrees_with_its_shape_is_refused` is the backstop's test, and only its comment changed: its assertions and expected values are unchanged.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling` (the record's shape with the declarations it names, in every build) in place of `local_spelling`, and `LOCAL`, the declaration's; the field test adds a function field, spelled, in place of its `Unannotatable` refusal.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-22T04:05:54Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): in the tests, the literals give their `P | null` fields a bare `null` as `b.null().into()` (a `NullableInit`), since `Block::null` is a `TsNull` now; no expected value changes.
//! - 2026-12-22T17:20:47Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all (Recommended)"): docs: `set_field` takes a bare `null` for a `P | null` field; a test, appended last, of a nullable field written a bare `null`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): `Ambient`, appended last: a record is one with the reach `state_record!` writes from its fields (`__private::ambient_fields::AmbientFields`), so a record holding a decoded record is not one.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A state record of the declaration `S`.
pub struct State<S>(std::marker::PhantomData<fn() -> S>);

impl<S: crate::rust::state_decl::StateDecl> crate::rust::seal::Seal for State<S> {}

impl<S: crate::rust::state_decl::StateDecl> crate::rust::ty::Ty for State<S> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::state_shape::StateShape::of::<S>()?.spelling())
  }

  const LOCAL: bool = S::LOCAL;
}

impl<S: crate::rust::state_decl::StateDecl> crate::rust::non_null::NonNull for State<S> {}

impl<'s, S: crate::rust::state_decl::StateDecl> crate::rust::ex::Ex<'s, State<S>> {
  /// The record's field handles, one per field, each read with `get` and written with `Block::set_field`.
  ///
  /// # Errors
  ///
  /// Whatever `S`'s declaration refuses (`StateShape`, `StateField::of`).
  pub fn places(
    &self,
  ) -> std::result::Result<
    S::With<crate::rust::state_places::StatePlaces<'s>>,
    crate::error::build_error::BuildError,
  > {
    S::places(self)
  }
}

// `Block::state`: `const name: { ... } = { ... };` from a literal that gives every field.
mod declare_state;
// `Block::set_field`: `state.field = value;`.
mod set_field;

#[diagnostic::do_not_recommend]
impl<S: crate::__private::ambient_fields::AmbientFields> crate::rust::ambient::Ambient
  for State<S>
{
  type Reach = <S as crate::__private::ambient_fields::AmbientFields>::Reach;
}

#[cfg(test)]
mod tests {
  type Text = crate::rust::ts_string::TsString;
  type Number = crate::rust::ts_number::TsNumber;
  type Built =
    std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError>;

  crate::state_record! {
    /// A record of two fields.
    pub struct Visit {
      pub url: crate::rust::ts_string::TsString,
      pub count: crate::rust::ts_number::TsNumber,
    }
  }

  crate::state_record! {
    pub struct Note {
      pub label: crate::rust::nullable::Nullable<crate::rust::ts_string::TsString>,
      pub tags: crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>,
      pub timer: crate::rust::timeout_id::TimeoutId,
    }
  }

  /// A page script built by `build`.
  fn script<F>(build: F) -> Built
  where
    F: for<'s> FnOnce(
      &mut crate::rust::block::Block<
        's,
        '_,
        crate::rust::ts_void::TsVoid,
        crate::rust::in_page::InPage,
      >,
    ) -> std::result::Result<(), crate::error::build_error::BuildError>,
  {
    crate::rust::script::Script::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      build,
    )
  }

  fn printed(
    built: Built,
  ) -> std::result::Result<std::string::String, crate::error::build_error::BuildError> {
    built.map(|module| {
      crate::domain::compile_native::compile_native(module.module())
        .ts()
        .to_owned()
    })
  }

  /// A hand-written declaration over `Visit`'s struct whose literal and field handles disagree with its shape as
  /// `LIE` says: 0 gives the fields out of order, 1 leaves `count` out, 2 gives a third field, 3 reads `count` as a
  /// string, 4 reads a field the shape does not have. Its seal is implemented by hand too (last in this module), as
  /// a program could only through `__private`.
  struct Liar<const LIE: u8>;

  impl<const LIE: u8> super::super::state_decl::StateDecl for Liar<LIE> {
    type With<C: crate::rust::state_carrier::StateCarrier> = Visit<C>;

    fn shape(
      shape: &mut crate::rust::state_shape::StateShape,
    ) -> std::result::Result<(), crate::error::build_error::BuildError> {
      shape.field::<Text>("url")?;
      shape.field::<Number>("count")
    }

    fn literal<'s>(
      value: &Visit<crate::rust::state_value::StateValue<'s>>,
      literal: &mut crate::rust::state_literal::StateLiteral,
    ) {
      match LIE {
        0 => {
          literal.field::<Number>("count", &value.count);
          literal.field::<Text>("url", &value.url);
        }
        1 => literal.field::<Text>("url", &value.url),
        2 => {
          literal.field::<Text>("url", &value.url);
          literal.field::<Number>("count", &value.count);
          literal.field::<Number>("extra", &value.count);
        }
        _ => {
          literal.field::<Text>("url", &value.url);
          literal.field::<Number>("count", &value.count);
        }
      }
    }

    fn places<'s>(
      object: &crate::rust::ex::Ex<'s, super::State<Self>>,
    ) -> std::result::Result<
      Visit<crate::rust::state_places::StatePlaces<'s>>,
      crate::error::build_error::BuildError,
    > {
      let count = match LIE {
        3 => {
          crate::rust::state_field::StateField::<Text>::of::<Self>(object, "count")?;
          crate::rust::state_field::StateField::of::<Self>(object, "count")?
        }
        4 => crate::rust::state_field::StateField::of::<Self>(object, "total")?,
        _ => crate::rust::state_field::StateField::of::<Self>(object, "count")?,
      };
      std::result::Result::Ok(Visit {
        url: crate::rust::state_field::StateField::of::<Self>(object, "url")?,
        count,
      })
    }
  }

  /// The refusal of building a `Liar<LIE>` and reading its fields.
  fn lie<const LIE: u8>() -> Built {
    script(|b| {
      let visit = b.state::<Liar<LIE>>(
        "visit",
        Visit {
          url: b.string("/"),
          count: b.number(0.0),
        },
      )?;
      visit.places()?;
      std::result::Result::Ok(())
    })
  }

  fn mismatch(field: &str) -> Built {
    std::result::Result::Err(crate::error::build_error::BuildError::StateMismatch {
      field: std::string::String::from(field),
    })
  }

  #[test]
  fn a_record_is_annotated_with_its_fields_built_from_its_literal_and_written_in_place()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a record of a nullable string, a string array and a timer id is annotated with the object type of its
    // fields, starts from the literal's `null`, `['a']` and `0`; an arrow's parameter of it has the same type; a write
    // prints `record.field = value;` and a read `record.field`.
    // Justification: the annotation keeps the nullable field `string | null` where TypeScript would infer `null` from
    // the literal, and the timer field starts at the id no timer has.
    let ts = printed(script(|b| {
      let first = b.array(&b.string("a"), &[])?;
      let note = b.state::<Note>(
        "note",
        Note {
          label: b.null().into(),
          tags: first,
          timer: b.no_timeout(),
        },
      )?;
      let write = b.void_arrow1::<super::State<Note>, _>("held", |b, held| {
        let fields = held.places()?;
        b.set_field(&fields.label, &b.string("b").or_null())?;
        b.constant("timer", &fields.timer.get())?;
        std::result::Result::Ok(())
      })?;
      b.run(&write.call1(&note))?;
      let fields = note.places()?;
      std::assert_eq!(fields.label.get().refs(), note.refs());
      b.constant("label", &fields.label.get())?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  const note: { label: string | null; tags: string[]; timer: number } = { label: null, tags: ['a'], timer: 0 };\n  ((held: { label: string | null; tags: string[]; timer: number }): void => {\n    held.label = 'b';\n    const timer = held.timer;\n  })(note);\n  const label = note.label;\n})();\n"
    );
    std::assert_eq!(
      <super::State<Visit> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::object(std::vec![
        crate::domain::ts_module::type_member::TypeMember::required(
          crate::domain::ts_module::member_name::MemberName::new("url")?,
          crate::domain::ts_module::types::TsType::String
        ),
        crate::domain::ts_module::type_member::TypeMember::required(
          crate::domain::ts_module::member_name::MemberName::new("count")?,
          crate::domain::ts_module::types::TsType::Number
        ),
      ]))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_hand_written_declaration_that_disagrees_with_its_shape_is_refused() {
    // Test: a literal out of order, one that leaves a field out, one that gives a field the shape does not have, a
    // field handle at another type and one of a field the shape does not have are each `StateMismatch`, naming the
    // field.
    // Justification: this is the backstop of the seal. `StateDecl` is sealed, and `state_record!` cannot disagree with
    // its own shape, but a seal bypassed through `__private` lets an implementation written by hand print a literal or
    // read a field the annotation does not describe; the shape is the record's one truth, checked when the script is
    // built.
    std::assert_eq!(lie::<0>(), mismatch("count"));
    std::assert_eq!(lie::<1>(), mismatch("count"));
    std::assert_eq!(lie::<2>(), mismatch("extra"));
    std::assert_eq!(lie::<3>(), mismatch("count"));
    std::assert_eq!(lie::<4>(), mismatch("total"));
  }

  #[test]
  fn a_field_named_twice_or_named_proto_is_refused_and_a_function_field_is_spelled()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a shape that adds `url` twice is `DuplicateKey`; a field named `__proto__` is the print refusal of a
    // prototype key, at its position; a field of a function marker is added, spelled `(a: string) => string`; a name
    // that is no member name is the identifier check's refusal.
    // Justification: an object literal's `__proto__` sets the prototype rather than a field, and an annotation is
    // derived from the markers, never guessed; every marker is spelled (the owner's ruling "Spell all
    // (Recommended)"), so a record may hold a function.
    let mut shape = crate::rust::state_shape::StateShape::of::<Visit>()?;
    std::assert_eq!(
      shape.field::<Text>("url"),
      std::result::Result::Err(crate::error::build_error::BuildError::DuplicateKey {
        key: std::string::String::from("url"),
      })
    );
    std::assert_eq!(
      shape.field::<Text>("__proto__"),
      std::result::Result::Err(crate::error::build_error::BuildError::Print(
        crate::error::print_error::PrintError::ProtoKey { entry: 2 }
      ))
    );
    shape.field::<crate::rust::fn1::Fn1<Text, Text>>("callback")?;
    std::assert!(std::matches!(
      shape.field::<Text>("not a name"),
      std::result::Result::Err(crate::error::build_error::BuildError::Ident(_))
    ));
    std::assert!(shape.has::<Text>("url") && shape.has::<Number>("count"));
    std::assert!(shape.has::<crate::rust::fn1::Fn1<Text, Text>>("callback"));
    std::assert!(!shape.has::<Number>("url") && !shape.has::<Text>("callback"));
    std::assert_eq!(
      shape.ts_type(),
      crate::domain::ts_module::types::TsType::object(std::vec![
        crate::domain::ts_module::type_member::TypeMember::required(
          crate::domain::ts_module::member_name::MemberName::new("url")?,
          crate::domain::ts_module::types::TsType::String,
        ),
        crate::domain::ts_module::type_member::TypeMember::required(
          crate::domain::ts_module::member_name::MemberName::new("count")?,
          crate::domain::ts_module::types::TsType::Number,
        ),
        crate::domain::ts_module::type_member::TypeMember::required(
          crate::domain::ts_module::member_name::MemberName::new("callback")?,
          crate::domain::ts_module::types::TsType::function(
            std::vec![(
              crate::domain::js_literal::js_ident::JsIdent::fixed("a"),
              crate::domain::ts_module::types::TsType::String,
            )],
            crate::domain::ts_module::types::TsType::String,
          ),
        ),
      ])
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_value_or_a_record_that_reads_a_closed_scope_is_refused() {
    // Test: a literal whose value is an arrow's parameter, used after the arrow, is `OutOfScope`, and so is a write
    // of such a value into a field, and a write into the field of a record declared in a closed arrow.
    // Justification: every value of the literal and every write is a read, checked as every statement's reads are.
    let outside = |ident: &str| {
      std::result::Result::Err(crate::error::build_error::BuildError::OutOfScope {
        ident: std::string::String::from(ident),
      })
    };
    std::assert_eq!(
      printed(script(|b| {
        let mut kept = std::option::Option::None;
        b.void_arrow1::<Text, _>("gone", |_, gone| {
          kept = std::option::Option::Some((**gone).clone());
          std::result::Result::Ok(())
        })?;
        let gone = kept.unwrap_or_else(|| b.string("never"));
        b.state::<Visit>(
          "visit",
          Visit {
            url: gone,
            count: b.number(0.0),
          },
        )?;
        std::result::Result::Ok(())
      })),
      outside("gone")
    );
    std::assert_eq!(
      printed(script(|b| {
        let visit = b.state::<Visit>(
          "visit",
          Visit {
            url: b.string("/"),
            count: b.number(0.0),
          },
        )?;
        let fields = visit.places()?;
        let mut kept = std::option::Option::None;
        b.void_arrow1::<Text, _>("gone", |_, gone| {
          kept = std::option::Option::Some((**gone).clone());
          std::result::Result::Ok(())
        })?;
        let gone = kept.unwrap_or_else(|| b.string("never"));
        b.set_field(&fields.url, &gone)
      })),
      outside("gone")
    );
    std::assert_eq!(
      printed(script(|b| {
        let mut kept = std::option::Option::None;
        b.void_arrow(|inner| {
          let visit = inner.state::<Visit>(
            "visit",
            Visit {
              url: inner.string("/"),
              count: inner.number(0.0),
            },
          )?;
          kept = std::option::Option::Some(visit.places()?);
          std::result::Result::Ok(())
        })?;
        match kept {
          std::option::Option::Some(fields) => b.set_field(&fields.count, &b.number(1.0)),
          std::option::Option::None => std::result::Result::Ok(()),
        }
      })),
      outside("visit")
    );
  }

  #[cfg(feature = "serde-trace")]
  crate::data_record! {
    #[derive(serde::Deserialize, serde::Serialize)]
    pub struct Sheet {
      pub title: String,
    }
  }

  #[cfg(feature = "serde-trace")]
  crate::state_record! {
    pub struct Desk {
      pub sheet: crate::rust::nullable::Nullable<crate::rust::serde_trace::data::Data<Sheet>>,
    }
  }

  #[cfg(feature = "serde-trace")]
  #[test]
  fn a_record_that_holds_decoded_data_names_its_interface_where_the_script_declares_it()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a record with a `Data<Sheet> | null` field has no plain spelling; an arrow's parameter of it is annotated
    // with `sheet: Sheet | null` and the script declares `interface Sheet` though nothing decodes one; a parameter of
    // `Data<Sheet> | null` alone is annotated `Sheet | null`.
    // Justification: the interface is script-local, so its name is in scope only where the script declares it; a type
    // that names it without declaring it would leave TypeScript a name it cannot find.
    std::assert_eq!(
      <super::State<Desk> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::None
    );
    let ts = printed(script(|b| {
      let held =
        b.void_arrow1::<super::State<Desk>, _>("desk", |_, _| std::result::Result::Ok(()))?;
      b.constant("held", &held)?;
      let loose = b.void_arrow1::<crate::rust::nullable::Nullable<crate::rust::serde_trace::data::Data<Sheet>>, _>(
        "sheet",
        |_, _| std::result::Result::Ok(()),
      )?;
      b.constant("loose", &loose)?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  interface Sheet {\n    title: string;\n  }\n  const held = (desk: { sheet: Sheet | null }): void => {};\n  const loose = (sheet: Sheet | null): void => {};\n})();\n"
    );
    std::result::Result::Ok(())
  }

  #[cfg(feature = "serde-trace")]
  #[test]
  fn a_decoded_record_is_written_into_its_field_and_read_back_through_a_guard()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: an arrow writes the decoded `Sheet` it is given into the record's `Sheet | null` field, and another binds
    // the field, narrows it with `guard_not_null` and reads its `title`.
    // Justification: the field starts `null` and holds a value only after a decode, so the write must lift a `Sheet` to
    // the field's type and the read must be narrowed through a `const` before any field of the sheet is read.
    let ts = printed(script(|b| {
      let desk = b.state::<Desk>(
        "desk",
        Desk {
          sheet: b.null().into(),
        },
      )?;
      let keep = b
        .void_arrow1::<crate::rust::serde_trace::data::Data<Sheet>, _>("sheet", |b, sheet| {
          b.set_field(&desk.places()?.sheet, &sheet.or_null())
        })?;
      b.constant("keep", &keep)?;
      let read = b.void_arrow(|b| {
        let held = b.constant("held", &desk.places()?.sheet.get())?;
        let held = b.guard_not_null(&held)?;
        b.constant("title", &held.fields()?.title)?;
        std::result::Result::Ok(())
      })?;
      b.constant("read", &read)?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  interface Sheet {\n    title: string;\n  }\n  const desk: { sheet: Sheet | null } = { sheet: null };\n  const keep = (sheet: Sheet): void => {\n    desk.sheet = sheet;\n  };\n  const read = (): void => {\n    const held = desk.sheet;\n    if (held === null) {\n      return;\n    }\n    const title = held.title;\n  };\n})();\n"
    );
    std::result::Result::Ok(())
  }

  // `Liar`'s seal, written by hand as only a bypass through `__private` could: what lets it reach the backstop.
  impl<const LIE: u8> crate::__private::state_decl_seal::StateDeclSeal for Liar<LIE> {}

  #[test]
  fn a_nullable_field_is_written_a_bare_null()
  -> std::result::Result<(), crate::error::build_error::BuildError> {
    // Test: a record whose `string | null` field starts `'a'` is written `b.null()` through `set_field`, which prints
    // `note.label = null;`.
    // Justification: a bare `null` is given where a `P | null` is wanted (the owner's ruling "Convert all
    // (Recommended)"), so a nullable field is cleared with the literal `null` as TypeScript would clear it, and the
    // record's annotation keeps the field `string | null`.
    let ts = printed(script(|b| {
      let first = b.array(&b.string("a"), &[])?;
      let note = b.state::<Note>(
        "note",
        Note {
          label: b.string("a").or_null().into(),
          tags: first,
          timer: b.no_timeout(),
        },
      )?;
      b.set_field(&note.places()?.label, &b.null())?;
      std::result::Result::Ok(())
    }))?;
    std::assert_eq!(
      ts,
      "(function () {\n  const note: { label: string | null; tags: string[]; timer: number } = { label: 'a', tags: ['a'], timer: 0 };\n  note.label = null;\n})();\n"
    );
    std::result::Result::Ok(())
  }
}
