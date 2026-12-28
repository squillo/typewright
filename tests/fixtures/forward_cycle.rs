//! Three top-level functions in a cycle, `ping -> pong -> pang -> ping`, built through nested forwards (G20) and
//! shared by the byte pins, the corpus and the Boa vector.
//!
//! Each function adds its name to a trail; `pang` calls `ping` with the depth one lower, and `ping` ends the trail at
//! depth 0, so the cycle runs `depth` times and stops. `ping` and `pong` call functions that have no body yet when
//! their own bodies are built: that is what the forward handle is for. The forwards nest, `ping` in `pong`'s gap and
//! `pong` in `pang`'s, so the innermost, `ping`, is defined and printed first; `pong`'s closure hands `ping` out with
//! its body, and `pang`'s hands it on to the top level, which calls both `ping` and `pang`.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): built through `Block::forward` and nested `Gap::forward`s, `ping` inside `pong` inside `pang`, each closure returning its body (and `ping`, handed out); the same program, byte for byte.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

pub fn program() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Number = typewright::rust::ts_number::TsNumber;
  type Text = typewright::rust::ts_string::TsString;
  type Step = typewright::rust::fn1::Fn1<Number, Text>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let (pang, ping) = b.forward::<Step, _>("pang", |gap, pang| {
        let (_, ping) = gap.forward::<Step, _>("pong", |gap, pong| {
          let ping = gap.forward::<Step, _>("ping", |gap, _| {
            gap.arrow1("depth", |b, depth| {
              let last = depth.strict_eq(&b.number(0.0));
              let on = b.string("ping>").concat(&pong.call1(depth));
              Ok(last.choose(&b.string("end"), &on))
            })
          })?;
          let body = gap.arrow1("depth", |b, depth| {
            Ok(b.string("pong>").concat(&pang.call1(depth)))
          })?;
          Ok((body, ping))
        })?;
        let body = gap.arrow1("depth", |b, depth| {
          let lower = depth.plus_number(&b.number(-1.0));
          Ok(b.string("pang>").concat(&ping.call1(&lower)))
        })?;
        Ok((body, ping))
      })?;
      b.constant("trail", &ping.call1(&b.number(2.0)))?;
      b.constant("tail", &pang.call1(&b.number(1.0)))?;
      Ok(())
    },
  )
}
