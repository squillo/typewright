//! Three top-level functions in a cycle, `ping -> pong -> pang -> ping`, built through forward handles (G20) and
//! shared by the byte pins, the corpus and the Boa vector.
//!
//! Each function adds its name to a trail; `pang` calls `ping` with the depth one lower, and `ping` ends the trail at
//! depth 0, so the cycle runs `depth` times and stops. `ping` and `pong` call functions that have no body yet when
//! their own bodies are built: that is what the forward handle is for.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

pub fn program() -> std::result::Result<
  typewright::domain::ts_module::module::TsModule,
  typewright::error::build_error::BuildError,
> {
  type Number = typewright::rust::ts_number::TsNumber;
  type Text = typewright::rust::ts_string::TsString;
  type Step = typewright::rust::fn1::Fn1<Number, Text>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let ping = b.forward::<Step>("ping")?;
      let pong = b.forward::<Step>("pong")?;
      let pang = b.forward::<Step>("pang")?;
      let body = b.arrow1("depth", |b, depth| {
        let last = depth.strict_eq(&b.number(0.0));
        let on = b.string("ping>").concat(&pong.call1(depth));
        Ok(last.choose(&b.string("end"), &on))
      })?;
      let ping = b.define(ping, &body)?;
      let body = b.arrow1("depth", |b, depth| {
        Ok(b.string("pong>").concat(&pang.call1(depth)))
      })?;
      b.define(pong, &body)?;
      let body = b.arrow1("depth", |b, depth| {
        let lower = depth.plus_number(&b.number(-1.0));
        Ok(b.string("pang>").concat(&ping.call1(&lower)))
      })?;
      let pang = b.define(pang, &body)?;
      b.constant("trail", &ping.call1(&b.number(2.0)))?;
      b.constant("tail", &pang.call1(&b.number(1.0)))?;
      Ok(())
    },
  )
}
