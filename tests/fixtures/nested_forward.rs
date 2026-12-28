//! Forward functions inside a nested block, shared by the byte pins, the corpus and the Boa vectors that run it as a
//! classic script and as a module (the owner's ruling "Allow it, prove at run (Recommended)").
//!
//! Two places a forward may stand besides the script's top level:
//! - an `if`'s block: `ping` and `pong` call each other, `ping` nested in `pong`'s gap, and `pong(2)` is called in
//!   that block and kept in `inner`, the block's own `const`;
//! - an arrow's body: `count(from)` declares `down`, which calls itself once per step down to 0, and returns
//!   `down(from)`; the top level keeps `count(3)` in `steps`.
//!
//! A classic script runs in sloppy mode, where a function declared in a block also gets a `var` binding in the
//! enclosing function (Annex B.3.3); a module runs in strict mode, where it does not. The vectors show both modes
//! return the same values and that neither creates a global.
//!
//! Revision History
//! - 2026-12-14T13:10:19Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Allow it, prove at run (Recommended)"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program(
  kind: typewright::domain::artifact::script_kind::ScriptKind,
) -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Number = typewright::rust::ts_number::TsNumber;
  type Text = typewright::rust::ts_string::TsString;
  type Step = typewright::rust::fn1::Fn1<Number, Text>;
  type Count = typewright::rust::fn1::Fn1<Number, Number>;
  typewright::rust::script::Script::iife(
    kind,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let yes = b.boolean(true);
      b.if_(&yes, |b| {
        let pong = b.forward::<Step, _>("pong", |gap, pong| {
          let ping = gap.forward::<Step, _>("ping", |gap, _| {
            gap.arrow1("depth", |b, depth| {
              let last = depth.strict_eq(&b.number(0.0));
              let on = b.string("ping>").concat(&pong.call1(depth));
              Ok(last.choose(&b.string("end"), &on))
            })
          })?;
          gap.arrow1("depth", |b, depth| {
            let lower = depth.plus_number(&b.number(-1.0));
            Ok(b.string("pong>").concat(&ping.call1(&lower)))
          })
        })?;
        b.constant("inner", &pong.call1(&b.number(2.0)))?;
        Ok(())
      })?;
      let count = b.arrow1::<Number, Number, _>("from", |b, from| {
        let down = b.forward::<Count, _>("down", |gap, down| {
          gap.arrow1("n", |b, n| {
            let zero = b.number(0.0);
            let rest = down.call1(&n.plus_number(&b.number(-1.0)));
            Ok(
              n.strict_eq(&zero)
                .choose(&zero, &rest.plus_number(&b.number(1.0))),
            )
          })
        })?;
        Ok(down.call1(from))
      })?;
      let count = b.constant("count", &count)?;
      b.constant("steps", &count.call1(&b.number(3.0)))?;
      Ok(())
    },
  )
}
