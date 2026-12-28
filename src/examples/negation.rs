//! `Ex<TsBoolean>::not`: `!x`, a compound operand kept in its group, each result reported as text through a host
//! `report(key, text)`.
//!
//! Revision History
//! - 2026-12-10T13:21:34Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G12).
//! - 2026-12-22T02:22:21Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `report` names its place, `InPage`, in its type, and `function2` takes a name alone (census mechanism D). Printed output unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The program, as a classic script: `report` of `String(!yes)` under `plain`, of `String(!(yes && no))` under
/// `both`, of `String(!(no || yes))` under `either` and of `String(!!no)` under `twice`, where `yes` is `true` and
/// `no` is `false`.
///
/// # Errors
///
/// None in practice: every name is fixed.
pub fn program()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;
  let report = crate::rust::foreign_global::ForeignGlobal::<
    crate::rust::fn2::Fn2<Text, Text, Void>,
    crate::rust::in_page::InPage,
  >::function2("report")?;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let yes = b.constant("yes", &b.boolean(true))?;
      let no = b.constant("no", &b.boolean(false))?;
      for (key, value) in [
        ("plain", yes.not()),
        ("both", yes.and(&no).not()),
        ("either", no.or(&yes).not()),
        ("twice", no.not().not()),
      ] {
        let text = b.string_of(&value)?;
        let call = b.foreign_call2(&report, &b.string(key), &text)?;
        b.run(&call)?;
      }
      std::result::Result::Ok(())
    },
  )
}
