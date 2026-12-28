//! The popup's toggle read: `chrome.storage.local.get` of one key computed at run time (`stc.toggle.` and an
//! origin), the item at that key read as an OWN field of the stored object (`Block::json_field_at`), and the value
//! narrowed to a boolean by an early-return guard (`Block::guard_boolean`). The read is reported as JSON text under
//! `seen` before the guard, and the boolean under `enabled` after it, through a host `report(key, text)`.
//!
//! Revision History
//! - 2026-12-10T13:21:34Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G15).
//! - 2026-12-22T02:22:21Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `report` names its place, `InPage`, in its type, and `function2` takes a name alone (census mechanism D). Printed output unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The program, as a classic script, reading the key `prefix + origin` (the popup's prefix is `stc.toggle.`).
///
/// # Errors
///
/// None in practice: every name is fixed.
pub fn program(
  prefix: &str,
  origin: &str,
) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  let report = crate::rust::foreign_global::ForeignGlobal::<
    crate::rust::fn2::Fn2<Text, Text, Void>,
    crate::rust::in_page::InPage,
  >::function2("report")?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let origin = b.constant("origin", &b.string(origin))?;
      let key = b.constant("key", &b.string(prefix).concat(&origin))?;
      let keys = b.array(&key, &[])?;
      let pending = b.storage_get(&keys)?;
      let read = b.void_arrow1::<crate::rust::json_value::JsonValue, _>("items", |b, items| {
        let field = b.json_field_at(items, &key)?;
        let raw = b.constant("raw", &field)?;
        let seen = b.json_stringify(&raw)?;
        let call = b.foreign_call2(&report, &b.string("seen"), &seen)?;
        b.run(&call)?;
        let enabled = b.guard_boolean(&raw)?;
        let text = b.string_of(&enabled)?;
        let call = b.foreign_call2(&report, &b.string("enabled"), &text)?;
        b.run(&call)
      })?;
      b.run(&pending.then(&read)?)
    },
  )
}
