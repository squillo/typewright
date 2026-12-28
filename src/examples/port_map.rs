//! A `chrome.runtime.Port` as an arrow's parameter and as a map's value: the port `chrome.runtime.connect` opens is
//! handed to an arrow that keeps it in a `Map< string, chrome.runtime.Port>`, read back, guarded and sent a message.
//!
//! Revision History
//! - 2026-12-10T13:21:34Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G14).
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The program, as a classic script: the port named `popup` is kept under `popup`, read back and sent `'ready'`.
///
/// # Errors
///
/// None in practice: every name is fixed.
pub fn program()
-> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  type Port = crate::rust::runtime_port::RuntimePort;
  crate::rust::script::Script::iife(
    crate::domain::artifact::script_kind::ScriptKind::Classic,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let ports = b.map::<Port>("ports")?;
      let remember = b.void_arrow1::<Port, _>("port", |b, port| {
        let kept = ports.set(&b.string("popup"), port)?;
        b.run(&kept)
      })?;
      let remember = b.constant("remember", &remember)?;
      let opened = b.runtime_connect(&b.string("popup"))?;
      b.run(&remember.call1(&opened))?;
      let held = b.constant("held", &ports.get(&b.string("popup"))?)?;
      let held = b.guard_defined(&held)?;
      b.run(&held.post_message(&b.string("ready")))
    },
  )
}
