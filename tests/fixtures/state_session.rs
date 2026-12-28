//! A state record of every field kind the STC content script keeps (G21), shared by the byte pins, the corpus and the
//! Boa vector: a string, a boolean, a number, a nullable string, a string array, a timer id, a nullable module
//! namespace and a nullable decoded record. It is built from a literal that gives every field, passed to an arrow that
//! writes four fields in place and reads two of them back, and read after the arrow has run twice.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T15:04:23Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): `Shim` and `Run` are declared with `module_contract!` and `module_export!`, the only implementations of the now sealed `ModuleContract` and `ModuleExport`; the same export, name and marker.
//! - 2026-12-22T04:06:13Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the literal gives its three `P | null` fields a bare `null` as `b.null().into()` (a `NullableInit`), since `Block::null` is a `TsNull` now; the `Text` alias, which only named the null's type, is gone. The program builds the same bytes.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

typewright::data_record! {
  #[derive(serde::Deserialize, serde::Serialize)]
  pub struct Page {
    pub title: String,
  }
}

/// The contract of the shim module the session may hold once it is imported.
pub struct Shim;

typewright::module_contract! {
  impl ModuleContract for Shim {
    exports = [Run];
  }
}

/// `run(input: string): string`.
pub struct Run;

typewright::module_export! {
  impl ModuleExport for Run {
    type Contract = Shim;
    type Signature = typewright::rust::fn1::Fn1<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_string::TsString,
    >;
    const NAME = "run";
  }
}

typewright::state_record! {
  /// What the content script remembers about its tab.
  pub struct Session {
    pub url: typewright::rust::ts_string::TsString,
    pub active: typewright::rust::ts_boolean::TsBoolean,
    pub count: typewright::rust::ts_number::TsNumber,
    pub label: typewright::rust::nullable::Nullable<typewright::rust::ts_string::TsString>,
    pub tags: typewright::rust::ts_array::TsArray<typewright::rust::ts_string::TsString>,
    pub timer: typewright::rust::timeout_id::TimeoutId,
    pub shim: typewright::rust::nullable::Nullable<typewright::rust::namespace::Namespace<Shim>>,
    pub page: typewright::rust::nullable::Nullable<typewright::rust::serde_trace::data::Data<Page>>,
  }
}

pub fn program() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Tab = typewright::rust::state::State<Session>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let first = b.array(&b.string("home"), &[])?;
      let session = b.state::<Session>(
        "session",
        Session {
          url: b.string("/home"),
          active: b.boolean(true),
          count: b.number(0.0),
          label: b.null().into(),
          tags: first,
          timer: b.no_timeout(),
          shim: b.null().into(),
          page: b.null().into(),
        },
      )?;
      let touch = b.void_arrow1::<Tab, _>("tab", |b, tab| {
        let fields = tab.places()?;
        b.set_field(
          &fields.count,
          &fields.count.get().plus_number(&b.number(1.0)),
        )?;
        b.set_field(&fields.label, &b.string("seen").or_null())?;
        b.set_field(&fields.active, &b.boolean(false))?;
        b.set_field(&fields.url, &fields.url.get().concat(&b.string("#")))?;
        b.run(&fields.tags.get().push(&b.string("seen"))?)?;
        b.constant("seenCount", &fields.count.get())?;
        Ok(())
      })?;
      let touch = b.constant("touch", &touch)?;
      b.run(&touch.call1(&session))?;
      b.run(&touch.call1(&session))?;
      let fields = session.places()?;
      b.constant("count", &fields.count.get())?;
      b.constant("label", &fields.label.get())?;
      b.constant("active", &fields.active.get())?;
      b.constant("url", &fields.url.get())?;
      b.constant("tags", &fields.tags.get())?;
      b.constant("page", &fields.page.get())?;
      b.constant("timer", &fields.timer.get())?;
      Ok(())
    },
  )
}
