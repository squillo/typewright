//! A content script's overlay host (the owner's ruling "Shadow host door (Recommended)"): a `div` with a closed shadow
//! root, a menu `div` and its words put into the root, and the host mounted under `document.documentElement`,
//! byte-pinned in both projections and the audit projection, and written to the corpus with its typed-layer label, so
//! the strict TypeScript check and the oracle read it.
//!
//! Revision History
//! - 2026-12-27T23:29:40Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): NEW.
//! - 2026-12-28T01:56:47Z @AI(typewright-v1 0.2.0 Phase D door, rebased onto the overlay shadow host, on the owner's ruling "Opaque output (Recommended)"): `Script::iife` and `Script::content_script_iife` give a `Program`, so the tests compile `module.module()`.

/// The TypeScript projection of the overlay host.
const PRINTED_TS: &str = "(function () {\n  const host = document.createElement('div');\n  const root = host.attachShadow(({ mode: 'closed' } as ShadowRootInit));\n  const menu = document.createElement('div');\n  const typewright$range10 = menu;\n  const typewright$range11 = document.createTextNode('Stop');\n  typewright$range10.insertBefore(typewright$range11, null);\n  const typewright$range12 = root;\n  const typewright$range13 = menu;\n  typewright$range12.insertBefore(typewright$range13, null);\n  document.documentElement.insertBefore(host, null);\n})();\n";

/// The JavaScript projection: the TypeScript with its `as ShadowRootInit` erased.
const PRINTED_JS: &str = "(function () {\n  const host = document.createElement('div');\n  const root = host.attachShadow(({ mode: 'closed' }));\n  const menu = document.createElement('div');\n  const typewright$range10 = menu;\n  const typewright$range11 = document.createTextNode('Stop');\n  typewright$range10.insertBefore(typewright$range11, null);\n  const typewright$range12 = root;\n  const typewright$range13 = menu;\n  typewright$range12.insertBefore(typewright$range13, null);\n  document.documentElement.insertBefore(host, null);\n})();\n";

/// The audit projection: the TypeScript with each `const` annotated.
const PRINTED_AUDIT: &str = "(function () {\n  const host: HTMLDivElement = document.createElement('div');\n  const root: ShadowRoot = host.attachShadow(({ mode: 'closed' } as ShadowRootInit));\n  const menu: HTMLDivElement = document.createElement('div');\n  const typewright$range10: HTMLDivElement = menu;\n  const typewright$range11: Text = document.createTextNode('Stop');\n  typewright$range10.insertBefore(typewright$range11, null);\n  const typewright$range12: ShadowRoot = root;\n  const typewright$range13: HTMLDivElement = menu;\n  typewright$range12.insertBefore(typewright$range13, null);\n  document.documentElement.insertBefore(host, null);\n})();\n";

#[test]
fn an_overlay_host_takes_its_menu_into_a_closed_root_and_is_mounted_under_the_document_element()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a content script builds a shadow host, puts a menu `div` holding the word "Stop" into the closed root, and
  // mounts the host; the three projections are pinned byte for byte, and the corpus pair is the pair compiled.
  // Justification: this is the overlay's shape in a content script; the pinned TypeScript compiler checks the written
  // pair under --strict, and the oracle checks that the JavaScript is the TypeScript with its types erased.
  let module = typewright::rust::script::Script::content_script_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let (host, root) = b.shadow_host("host", "root")?;
      let menu = b.build_element("menu", typewright::rust::dom::tags::DivTag)?;
      let words = b.string("Stop");
      let label = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
        &*b.document(),
        &words,
      )?;
      b.insert_node_at_end(&menu.element(), &label)?;
      b.insert_node_at_end(&root, &menu)?;
      b.mount_on_root(&host)
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), PRINTED_AUDIT);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_shadow_host", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}
