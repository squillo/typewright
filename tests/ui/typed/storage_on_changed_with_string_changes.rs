//! Test: a storage-change listener that takes the changes as a string does not compile.
//! Justification: `chrome.storage.onChanged` hands its listener an object of changes, JSON data to narrow, and the
//! area's name; a listener typed otherwise would read a shape the browser never gives, so `storage_on_changed` takes a
//! function of exactly `JsonValue` and `TsString` returning nothing (G17).
//!
//! Revision History
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::content_script_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let listener = b.void_arrow2::<
        typewright::rust::ts_string::TsString,
        typewright::rust::ts_string::TsString,
        _,
      >(["changes", "area"], |_, _, _| std::result::Result::Ok(()))?;
      let _ = b.storage_on_changed(&listener)?;
      std::result::Result::Ok(())
    },
  );
}
