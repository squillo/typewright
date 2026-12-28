//! A content script that builds its overlay host once and publishes the overlay's entries on `globalThis` through
//! `Block::publish_global`, pinned in its three projections and written to the typed corpus for the oracle.
//!
//! Revision History
//! - 2026-12-28T04:47:10Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): NEW.

/// The overlay's entries, published under `overlay`.
struct Overlay;

/// `present(text)`: shows `text` in the overlay.
struct Present;

/// `restore()`: takes the overlay off the page.
struct Restore;

typewright::hook_contract! {
  impl HookContract for Overlay {
    const GLOBAL = "overlay";
    const ENTRIES = [Present, Restore];
  }
}

typewright::hook_entry! {
  impl HookEntry for Present {
    type Contract = Overlay;
    type Signature = typewright::rust::fn1::Fn1<
      typewright::rust::ts_string::TsString,
      typewright::rust::ts_void::TsVoid,
    >;
    const NAME = "present";
  }
}

typewright::hook_entry! {
  impl HookEntry for Restore {
    type Contract = Overlay;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "restore";
  }
}

/// The TypeScript projection of the published overlay.
const PRINTED_TS: &str = "(function () {\n  if (typeof Reflect.getOwnPropertyDescriptor(globalThis, 'overlay') === 'undefined') {\n    const host = document.createElement('div');\n    const root = host.attachShadow(({ mode: 'closed' } as ShadowRootInit));\n    const present = (text: string): void => {\n      const typewright$range10 = root;\n      const typewright$range11 = document.createTextNode(text);\n      typewright$range10.insertBefore(typewright$range11, null);\n      document.documentElement.insertBefore(host, null);\n    };\n    const restore = (): void => {\n      host.remove();\n    };\n    Reflect.set(globalThis, 'overlay', { present: present, restore: restore });\n  }\n})();\n";

/// The JavaScript projection: the TypeScript with its annotations and its `as ShadowRootInit` erased.
const PRINTED_JS: &str = "(function () {\n  if (typeof Reflect.getOwnPropertyDescriptor(globalThis, 'overlay') === 'undefined') {\n    const host = document.createElement('div');\n    const root = host.attachShadow(({ mode: 'closed' }));\n    const present = (text) => {\n      const typewright$range10 = root;\n      const typewright$range11 = document.createTextNode(text);\n      typewright$range10.insertBefore(typewright$range11, null);\n      document.documentElement.insertBefore(host, null);\n    };\n    const restore = () => {\n      host.remove();\n    };\n    Reflect.set(globalThis, 'overlay', { present: present, restore: restore });\n  }\n})();\n";

/// The audit projection: the TypeScript with each `const` annotated.
const PRINTED_AUDIT: &str = "(function () {\n  if (typeof Reflect.getOwnPropertyDescriptor(globalThis, 'overlay') === 'undefined') {\n    const host: HTMLDivElement = document.createElement('div');\n    const root: ShadowRoot = host.attachShadow(({ mode: 'closed' } as ShadowRootInit));\n    const present: (a: string) => void = (text: string): void => {\n      const typewright$range10: ShadowRoot = root;\n      const typewright$range11: Text = document.createTextNode(text);\n      typewright$range10.insertBefore(typewright$range11, null);\n      document.documentElement.insertBefore(host, null);\n    };\n    const restore: () => void = (): void => {\n      host.remove();\n    };\n    Reflect.set(globalThis, 'overlay', { present: present, restore: restore });\n  }\n})();\n";

#[test]
fn an_overlay_is_installed_once_and_its_entries_are_published_on_global_this()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a content script publishes `present` and `restore` under `overlay`: unless `globalThis` already has that
  // own property, it builds a shadow host, a `present` that puts a text node into the closed root and mounts the
  // host, and a `restore` that removes it, then sets both entries; the three projections are pinned byte for byte,
  // and the corpus pair is the pair compiled.
  // Justification: this is the overlay's install-once shape; the pinned TypeScript compiler checks the written pair
  // under --strict, and the oracle checks that the JavaScript is the TypeScript with its types erased.
  let program = typewright::rust::script::Script::content_script_iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      b.publish_global::<Overlay, _>(|b, entries| {
        let (host, root) = b.shadow_host("host", "root")?;
        let present =
          b.void_arrow1::<typewright::rust::ts_string::TsString, _>("text", |b, text| {
            let line = typewright::rust::dom::core::document::DocumentMembers::create_text_node(
              &*b.document(),
              text,
            )?;
            b.insert_node_at_end(&root, &line)?;
            b.mount_on_root(&host)
          })?;
        let present = b.constant("present", &present)?;
        let restore = b.void_arrow(|b| {
          b.run(
            &typewright::rust::dom::core::child_node::ChildNodeMembers::remove(&host.element())?,
          )
        })?;
        let restore = b.constant("restore", &restore)?;
        entries.set::<Present>(&present);
        entries.set::<Restore>(&restore);
        std::result::Result::Ok(())
      })
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(program.module());
  std::assert_eq!(artifact.ts(), PRINTED_TS);
  std::assert_eq!(artifact.js(), PRINTED_JS);
  std::assert_eq!(artifact.audit_ts(), PRINTED_AUDIT);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_publish_global", program.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::result::Result::Ok(())
}
