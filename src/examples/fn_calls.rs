//! Calls of functions of two to five parameters, each argument of exactly its parameter's type (`call2` to `call5`):
//! a joining arrow of two strings, and arrows of three, four and five strings that report their arguments joined in
//! order through a host `report(key, text)`.
//!
//! Revision History
//! - 2026-12-10T13:21:34Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G11).
//! - 2026-12-22T02:22:21Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `report` names its place, `InPage`, in its type, and `function2` takes a name alone (census mechanism D). Printed output unchanged.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The program, as a classic script: `report('two', 'ab')`, then `'xyz'`, `'wxyz'` and `'vwxyz'` under `three`,
/// `four` and `five`.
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
      let join = b.arrow2::<Text, Text, Text, _>(["head", "tail"], |_, head, tail| {
        std::result::Result::Ok(head.concat(tail))
      })?;
      let join = b.constant("join", &join)?;
      let joined = b.constant("joined", &join.call2(&b.string("a"), &b.string("b")))?;
      let call = b.foreign_call2(&report, &b.string("two"), &joined)?;
      b.run(&call)?;
      let three = b.void_arrow3::<Text, Text, Text, _>(
        ["first", "second", "third"],
        |b, first, second, third| {
          let text = first.concat(second).concat(third);
          let call = b.foreign_call2(&report, &b.string("three"), &text)?;
          b.run(&call)
        },
      )?;
      let three = b.constant("three", &three)?;
      b.run(&three.call3(&b.string("x"), &b.string("y"), &b.string("z")))?;
      let four = b.void_arrow4::<Text, Text, Text, Text, _>(
        ["first", "second", "third", "fourth"],
        |b, first, second, third, fourth| {
          let text = first.concat(second).concat(third).concat(fourth);
          let call = b.foreign_call2(&report, &b.string("four"), &text)?;
          b.run(&call)
        },
      )?;
      let four = b.constant("four", &four)?;
      b.run(&four.call4(
        &b.string("w"),
        &b.string("x"),
        &b.string("y"),
        &b.string("z"),
      ))?;
      let five = b.void_arrow5::<Text, Text, Text, Text, Text, _>(
        ["first", "second", "third", "fourth", "fifth"],
        |b, first, second, third, fourth, fifth| {
          let text = first
            .concat(second)
            .concat(third)
            .concat(fourth)
            .concat(fifth);
          let call = b.foreign_call2(&report, &b.string("five"), &text)?;
          b.run(&call)
        },
      )?;
      let five = b.constant("five", &five)?;
      b.run(&five.call5(
        &b.string("v"),
        &b.string("w"),
        &b.string("x"),
        &b.string("y"),
        &b.string("z"),
      ))
    },
  )
}
