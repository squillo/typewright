//! One sample program for each generated area of lib.dom.d.ts (typewright-v1 TW-7 step (d), plan §6: "Each area adds
//! one sample program, printed and run through the oracle"). Each is a `const` holding a typed arrow over one of its
//! area's types, whose body reads one member that area generates:
//!
//! ```text
//! const sample = (value: AbortSignal): void => {
//!   const read = value.aborted;
//! };
//! ```
//!
//! A typed parameter reaches every area alike, including the ones a page script cannot reach a value of from
//! `document` today (no generated constructors), so each area's marker spells its type and its member trait reads
//! its member. Each test is gated on its own area's feature, not on `dom-all`, so the gate it needs is the one it
//! names; all run on the `--all-features` leg of `scripts/verify.sh`, and `scripts/verify.sh`'s area matrix checks
//! that each area's library builds alone. The `mathml` area declares no member of its own, so its sample reads the
//! `id` its element inherits from `Element`. The pinned text was read against the program it should print before it
//! was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-11-25T21:29:46Z @AI(typewright-v1 TW-7 step (d), the plan's §6 proof "a sample program" per area): NEW.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/dom_areas.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`); no test body or expected value changes otherwise. Its items lose their `dom-core` gate, because `main.rs` gates the module on `dom-core`; each area keeps its own.
//! - 2026-11-29T21:47:31Z @AI(typewright-v1 the typed-layer label, on the owner's ruling "Typed-layer stems (Recommended)"): `printed_and_written` writes through `corpus_typed::emit_typed`: every area sample is built through the typed layer, so each pair carries the `.layer` label. No expected value changes.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Compiles `module`, checks its TypeScript projection against `expected` byte for byte, and writes it to the
/// oracle's corpus as `name`, checking that the pair written is the pair compiled.
fn printed_and_written(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  expected: &str,
) -> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  let artifact = typewright::domain::compile_native::compile_native(module);
  std::assert_eq!(artifact.ts(), expected);
  let (typescript, javascript) = crate::corpus_typed::emit_typed(name, module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(javascript)?, artifact.js());
  std::result::Result::Ok(())
}

#[test]
fn the_core_area_reads_abort_signal_aborted()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `AbortSignal`, whose body reads its own `aborted` through
  // `AbortSignalMembers`; it prints `(value: AbortSignal): void` and `value.aborted`, and the oracle reads it.
  // Justification: `dom-core` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::core::abort_signal::AbortSignal, _>(
        "value",
        |inner, value| {
          let read =
            typewright::rust::dom::core::abort_signal::AbortSignalMembers::aborted(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_core",
    module.module(),
    "(function () {\n  const sample = (value: AbortSignal): void => {\n    const read = value.aborted;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-ui-events")]
#[test]
fn the_ui_events_area_reads_keyboard_event_key()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `KeyboardEvent`, whose body reads its own `key` through
  // `KeyboardEventMembers`; it prints `(value: KeyboardEvent): void` and `value.key`, and the oracle reads it.
  // Justification: `dom-ui-events` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::ui_events::keyboard_event::KeyboardEvent, _>(
          "value",
          |inner, value| {
            let read = typewright::rust::dom::ui_events::keyboard_event::KeyboardEventMembers::key(
              &**value,
            )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_ui_events",
    module.module(),
    "(function () {\n  const sample = (value: KeyboardEvent): void => {\n    const read = value.key;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-html")]
#[test]
fn the_html_area_reads_html_input_element_value()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `HtmlInputElement`, whose body reads its own `value` through
  // `HtmlInputElementMembers`; it prints `(value: HTMLInputElement): void` and `value.value`, and the oracle reads it.
  // Justification: `dom-html` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::html::html_input_element::HtmlInputElement, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::html::html_input_element::HtmlInputElementMembers::value(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_html",
    module.module(),
    "(function () {\n  const sample = (value: HTMLInputElement): void => {\n    const read = value.value;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-svg")]
#[test]
fn the_svg_area_reads_svg_angle_unit_type()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `SvgAngle`, whose body reads its own `unitType` through
  // `SvgAngleMembers`; it prints `(value: SVGAngle): void` and `value.unitType`, and the oracle reads it.
  // Justification: `dom-svg` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::svg::svg_angle::SvgAngle, _>(
        "value",
        |inner, value| {
          let read = typewright::rust::dom::svg::svg_angle::SvgAngleMembers::unit_type(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_svg",
    module.module(),
    "(function () {\n  const sample = (value: SVGAngle): void => {\n    const read = value.unitType;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-mathml")]
#[test]
fn the_mathml_area_reads_math_ml_element_id()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `MathMlElement`, whose body reads its inherited `Element` `id` through
  // `ElementMembers`; it prints `(value: MathMLElement): void` and `value.id`, and the oracle reads it.
  // Justification: `dom-mathml` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::mathml::math_ml_element::MathMlElement, _>(
          "value",
          |inner, value| {
            let read = typewright::rust::dom::core::element::ElementMembers::id(&**value)?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_mathml",
    module.module(),
    "(function () {\n  const sample = (value: MathMLElement): void => {\n    const read = value.id;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-animation")]
#[test]
fn the_animation_area_reads_animation_id()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `Animation`, whose body reads its own `id` through
  // `AnimationMembers`; it prints `(value: Animation): void` and `value.id`, and the oracle reads it.
  // Justification: `dom-animation` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::animation::Animation, _>(
        "value",
        |inner, value| {
          let read = typewright::rust::dom::animation::AnimationMembers::id(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_animation",
    module.module(),
    "(function () {\n  const sample = (value: Animation): void => {\n    const read = value.id;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-css")]
#[test]
fn the_css_area_reads_css_rule_css_text()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `CssRule`, whose body reads its own `cssText` through
  // `CssRuleMembers`; it prints `(value: CSSRule): void` and `value.cssText`, and the oracle reads it.
  // Justification: `dom-css` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::css::css_rule::CssRule, _>(
        "value",
        |inner, value| {
          let read = typewright::rust::dom::css::css_rule::CssRuleMembers::css_text(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_css",
    module.module(),
    "(function () {\n  const sample = (value: CSSRule): void => {\n    const read = value.cssText;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-window")]
#[test]
fn the_window_area_reads_window_closed()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `Window`, whose body reads its own `closed` through
  // `WindowMembers`; it prints `(value: Window): void` and `value.closed`, and the oracle reads it.
  // Justification: `dom-window` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample =
        b.void_arrow1::<typewright::rust::dom::window::Window, _>("value", |inner, value| {
          let read = typewright::rust::dom::window::WindowMembers::closed(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        })?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_window",
    module.module(),
    "(function () {\n  const sample = (value: Window): void => {\n    const read = value.closed;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-streams")]
#[test]
fn the_streams_area_reads_readable_stream_locked()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `ReadableStream`, whose body reads its own `locked` through
  // `ReadableStreamMembers`; it prints `(value: ReadableStream): void` and `value.locked`, and the oracle reads it.
  // Justification: `dom-streams` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::streams::readable_stream::ReadableStream, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::streams::readable_stream::ReadableStreamMembers::locked(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_streams",
    module.module(),
    "(function () {\n  const sample = (value: ReadableStream): void => {\n    const read = value.locked;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-net")]
#[test]
fn the_net_area_reads_close_event_code()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `CloseEvent`, whose body reads its own `code` through
  // `CloseEventMembers`; it prints `(value: CloseEvent): void` and `value.code`, and the oracle reads it.
  // Justification: `dom-net` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::net::close_event::CloseEvent, _>(
        "value",
        |inner, value| {
          let read = typewright::rust::dom::net::close_event::CloseEventMembers::code(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_net",
    module.module(),
    "(function () {\n  const sample = (value: CloseEvent): void => {\n    const read = value.code;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-files-storage")]
#[test]
fn the_files_storage_area_reads_blob_size()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `Blob`, whose body reads its own `size` through
  // `BlobMembers`; it prints `(value: Blob): void` and `value.size`, and the oracle reads it.
  // Justification: `dom-files-storage` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::files_storage::blob::Blob, _>(
        "value",
        |inner, value| {
          let read = typewright::rust::dom::files_storage::blob::BlobMembers::size(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_files_storage",
    module.module(),
    "(function () {\n  const sample = (value: Blob): void => {\n    const read = value.size;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-indexeddb")]
#[test]
fn the_indexeddb_area_reads_idb_index_multi_entry()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `IdbIndex`, whose body reads its own `multiEntry` through
  // `IdbIndexMembers`; it prints `(value: IDBIndex): void` and `value.multiEntry`, and the oracle reads it.
  // Justification: `dom-indexeddb` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::indexeddb::idb_index::IdbIndex, _>(
        "value",
        |inner, value| {
          let read =
            typewright::rust::dom::indexeddb::idb_index::IdbIndexMembers::multi_entry(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_indexeddb",
    module.module(),
    "(function () {\n  const sample = (value: IDBIndex): void => {\n    const read = value.multiEntry;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-crypto")]
#[test]
fn the_crypto_area_reads_crypto_key_extractable()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `CryptoKey`, whose body reads its own `extractable` through
  // `CryptoKeyMembers`; it prints `(value: CryptoKey): void` and `value.extractable`, and the oracle reads it.
  // Justification: `dom-crypto` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::crypto::crypto_key::CryptoKey, _>(
        "value",
        |inner, value| {
          let read =
            typewright::rust::dom::crypto::crypto_key::CryptoKeyMembers::extractable(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_crypto",
    module.module(),
    "(function () {\n  const sample = (value: CryptoKey): void => {\n    const read = value.extractable;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-canvas")]
#[test]
fn the_canvas_area_reads_offscreen_canvas_height()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `OffscreenCanvas`, whose body reads its own `height` through
  // `OffscreenCanvasMembers`; it prints `(value: OffscreenCanvas): void` and `value.height`, and the oracle reads it.
  // Justification: `dom-canvas` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::canvas::offscreen_canvas::OffscreenCanvas, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::canvas::offscreen_canvas::OffscreenCanvasMembers::height(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_canvas",
    module.module(),
    "(function () {\n  const sample = (value: OffscreenCanvas): void => {\n    const read = value.height;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-webgl")]
#[test]
fn the_webgl_area_reads_web_gl_active_info_size()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `WebGlActiveInfo`, whose body reads its own `size` through
  // `WebGlActiveInfoMembers`; it prints `(value: WebGLActiveInfo): void` and `value.size`, and the oracle reads it.
  // Justification: `dom-webgl` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::webgl::web_gl_active_info::WebGlActiveInfo, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::webgl::web_gl_active_info::WebGlActiveInfoMembers::size(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_webgl",
    module.module(),
    "(function () {\n  const sample = (value: WebGLActiveInfo): void => {\n    const read = value.size;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-webgpu")]
#[test]
fn the_webgpu_area_reads_gpu_adapter_info_architecture()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `GpuAdapterInfo`, whose body reads its own `architecture` through
  // `GpuAdapterInfoMembers`; it prints `(value: GPUAdapterInfo): void` and `value.architecture`, and the oracle reads it.
  // Justification: `dom-webgpu` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::webgpu::gpu_adapter_info::GpuAdapterInfo, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::webgpu::gpu_adapter_info::GpuAdapterInfoMembers::architecture(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_webgpu",
    module.module(),
    "(function () {\n  const sample = (value: GPUAdapterInfo): void => {\n    const read = value.architecture;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-media")]
#[test]
fn the_media_area_reads_media_stream_track_kind()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `MediaStreamTrack`, whose body reads its own `kind` through
  // `MediaStreamTrackMembers`; it prints `(value: MediaStreamTrack): void` and `value.kind`, and the oracle reads it.
  // Justification: `dom-media` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::media::media_stream_track::MediaStreamTrack, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::media::media_stream_track::MediaStreamTrackMembers::kind(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_media",
    module.module(),
    "(function () {\n  const sample = (value: MediaStreamTrack): void => {\n    const read = value.kind;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-webaudio")]
#[test]
fn the_webaudio_area_reads_audio_buffer_duration()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `AudioBuffer`, whose body reads its own `duration` through
  // `AudioBufferMembers`; it prints `(value: AudioBuffer): void` and `value.duration`, and the oracle reads it.
  // Justification: `dom-webaudio` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::webaudio::audio_buffer::AudioBuffer, _>(
        "value",
        |inner, value| {
          let read =
            typewright::rust::dom::webaudio::audio_buffer::AudioBufferMembers::duration(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_webaudio",
    module.module(),
    "(function () {\n  const sample = (value: AudioBuffer): void => {\n    const read = value.duration;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-webcodecs")]
#[test]
fn the_webcodecs_area_reads_encoded_audio_chunk_byte_length()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `EncodedAudioChunk`, whose body reads its own `byteLength` through
  // `EncodedAudioChunkMembers`; it prints `(value: EncodedAudioChunk): void` and `value.byteLength`, and the oracle reads it.
  // Justification: `dom-webcodecs` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::webcodecs::encoded_audio_chunk::EncodedAudioChunk, _>("value", |inner, value| {
        let read = typewright::rust::dom::webcodecs::encoded_audio_chunk::EncodedAudioChunkMembers::byte_length(&**value)?;
        inner.constant("read", &read)?;
        std::result::Result::Ok(())
      })?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_webcodecs",
    module.module(),
    "(function () {\n  const sample = (value: EncodedAudioChunk): void => {\n    const read = value.byteLength;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-webrtc")]
#[test]
fn the_webrtc_area_reads_rtc_certificate_expires()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `RtcCertificate`, whose body reads its own `expires` through
  // `RtcCertificateMembers`; it prints `(value: RTCCertificate): void` and `value.expires`, and the oracle reads it.
  // Justification: `dom-webrtc` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::webrtc::rtc_certificate::RtcCertificate, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::webrtc::rtc_certificate::RtcCertificateMembers::expires(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_webrtc",
    module.module(),
    "(function () {\n  const sample = (value: RTCCertificate): void => {\n    const read = value.expires;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-workers-messaging")]
#[test]
fn the_workers_messaging_area_reads_message_event_last_event_id()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `MessageEvent`, whose body reads its own `lastEventId` through
  // `MessageEventMembers`; it prints `(value: MessageEvent): void` and `value.lastEventId`, and the oracle reads it.
  // Justification: `dom-workers-messaging` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::workers_messaging::message_event::MessageEvent, _>("value", |inner, value| {
        let read = typewright::rust::dom::workers_messaging::message_event::MessageEventMembers::last_event_id(&**value)?;
        inner.constant("read", &read)?;
        std::result::Result::Ok(())
      })?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_workers_messaging",
    module.module(),
    "(function () {\n  const sample = (value: MessageEvent): void => {\n    const read = value.lastEventId;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-observers")]
#[test]
fn the_observers_area_reads_intersection_observer_root_margin()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `IntersectionObserver`, whose body reads its own `rootMargin` through
  // `IntersectionObserverMembers`; it prints `(value: IntersectionObserver): void` and `value.rootMargin`, and the oracle reads it.
  // Justification: `dom-observers` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::observers::intersection_observer::IntersectionObserver, _>("value", |inner, value| {
        let read = typewright::rust::dom::observers::intersection_observer::IntersectionObserverMembers::root_margin(&**value)?;
        inner.constant("read", &read)?;
        std::result::Result::Ok(())
      })?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_observers",
    module.module(),
    "(function () {\n  const sample = (value: IntersectionObserver): void => {\n    const read = value.rootMargin;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-performance")]
#[test]
fn the_performance_area_reads_performance_entry_duration()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `PerformanceEntry`, whose body reads its own `duration` through
  // `PerformanceEntryMembers`; it prints `(value: PerformanceEntry): void` and `value.duration`, and the oracle reads it.
  // Justification: `dom-performance` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::performance::performance_entry::PerformanceEntry, _>("value", |inner, value| {
        let read = typewright::rust::dom::performance::performance_entry::PerformanceEntryMembers::duration(&**value)?;
        inner.constant("read", &read)?;
        std::result::Result::Ok(())
      })?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_performance",
    module.module(),
    "(function () {\n  const sample = (value: PerformanceEntry): void => {\n    const read = value.duration;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-credentials-payments")]
#[test]
fn the_credentials_payments_area_reads_credential_id()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `Credential`, whose body reads its own `id` through
  // `CredentialMembers`; it prints `(value: Credential): void` and `value.id`, and the oracle reads it.
  // Justification: `dom-credentials-payments` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::credentials_payments::credential::Credential, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::credentials_payments::credential::CredentialMembers::id(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_credentials_payments",
    module.module(),
    "(function () {\n  const sample = (value: Credential): void => {\n    const read = value.id;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-devices")]
#[test]
fn the_devices_area_reads_gamepad_connected()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `Gamepad`, whose body reads its own `connected` through
  // `GamepadMembers`; it prints `(value: Gamepad): void` and `value.connected`, and the oracle reads it.
  // Justification: `dom-devices` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b.void_arrow1::<typewright::rust::dom::devices::gamepad::Gamepad, _>(
        "value",
        |inner, value| {
          let read = typewright::rust::dom::devices::gamepad::GamepadMembers::connected(&**value)?;
          inner.constant("read", &read)?;
          std::result::Result::Ok(())
        },
      )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_devices",
    module.module(),
    "(function () {\n  const sample = (value: Gamepad): void => {\n    const read = value.connected;\n  };\n})();\n",
  )
}

#[cfg(feature = "dom-xml-xpath")]
#[test]
fn the_xml_xpath_area_reads_xpath_result_boolean_value()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: a `const` holds a typed arrow over `XPathResult`, whose body reads its own `booleanValue` through
  // `XPathResultMembers`; it prints `(value: XPathResult): void` and `value.booleanValue`, and the oracle reads it.
  // Justification: `dom-xml-xpath` alone must give the marker its lib.dom.d.ts name and the member trait its member; a
  // wrong spelling or a missing member would print another script or fail to compile.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let sample = b
        .void_arrow1::<typewright::rust::dom::xml_xpath::x_path_result::XPathResult, _>(
          "value",
          |inner, value| {
            let read =
              typewright::rust::dom::xml_xpath::x_path_result::XPathResultMembers::boolean_value(
                &**value,
              )?;
            inner.constant("read", &read)?;
            std::result::Result::Ok(())
          },
        )?;
      b.constant("sample", &sample)?;
      std::result::Result::Ok(())
    },
  )?;
  printed_and_written(
    "area_xml_xpath",
    module.module(),
    "(function () {\n  const sample = (value: XPathResult): void => {\n    const read = value.booleanValue;\n  };\n})();\n",
  )
}
