//! Test: a `Promise<Animation>`'s `then` does not take a handler of `TsString`.
//! Justification: `then` hands its handler the promise's own value, so the handler's parameter is that value's type
//! and nothing else; `animation.finished.then((done: string): void => {})` is refused by TypeScript, and `then`'s
//! exact `Fn1<T, TsVoid>` refuses it here (the owner's ruling "Exact `then`").

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(&document, typewright::rust::click::Click, "event", true, |h, event| {
        let raw = event.target()?;
        let target = h.constant("target", &raw)?;
        let animation = h.guard_instance_of::<_, typewright::rust::dom::animation::Animation>(&target)?;
        let finished = typewright::rust::dom::animation::AnimationMembers::finished(&*animation)?;
        let wrong = h.void_arrow1::<typewright::rust::ts_string::TsString, _>("done", |_, _| std::result::Result::Ok(()))?;
        h.run(&finished.then(&wrong)?)?;
        std::result::Result::Ok(())
      })
    },
  );
}

// Revision History
// - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Exact `then`"): NEW.
