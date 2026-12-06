//! Test: a worker's script cannot read a class, even one whose static the worker has (`URL.revokeObjectURL`).
//! Justification: a class is a DOM value, and the capability audit refuses a class read where there is no DOM, so
//! `Block::class_of` asks `Has<Dom>` itself (TW-10 E3) and the refusal is a compile error before it is an audit
//! failure. The worker-shared classes open with the audit's exposure step (plan §7 step (e)), not here.

fn main() {
  let _ = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let url = b.string("blob:null/0");
      let class = b.class_of::<typewright::rust::dom::net::url::Url>()?;
      b.run(&class.revoke_object_url(&url)?)
    },
  );
}

// Revision History
// - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads, on the owner's rulings "Class handle" and "DOM for now"): NEW.
