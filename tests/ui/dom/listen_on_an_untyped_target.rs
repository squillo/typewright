//! Test: a `Node` is not a target `listen` takes.
//! Justification: `Node`'s nearest `addEventListener` is `EventTarget`'s untyped string form, keyed by no event map, so
//! no key's event is known on it; only a `ListenTarget` (a type whose listener lib.dom.d.ts keys) is taken. The node is
//! a click's target narrowed by `instanceof` (`Node` extends `EventTarget`), so `listen`'s bound is the only one that
//! fails.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(&document, typewright::rust::click::Click, "event", true, |h, event| {
        let raw = event.target()?;
        let target = h.constant("target", &raw)?;
        let node = h.guard_instance_of::<_, typewright::rust::dom::core::node::Node>(&target)?;
        h.listen(&*node, typewright::rust::click::Click, "ev", false, |_, _| std::result::Result::Ok(()))
      })
    },
  );
}

// Revision History
// - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
