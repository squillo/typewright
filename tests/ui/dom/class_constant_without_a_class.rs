//! Test: a constant of `WebGLRenderingContextBase`, a mixin with no global class, is not read from a class.
//! Justification: `WebGLRenderingContextBase` names only a type, so `WebGLRenderingContextBase.TEXTURE_2D` throws a
//! ReferenceError at run time and TypeScript refuses it (TS2693, "only refers to a type"); `class_constant` asks
//! `InstanceClass`, which only a type with a global class has. A value reads it instead (`DomConstant::of`).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let texture = b.class_constant(typewright::rust::dom::webgl::web_gl_rendering_context_base::WebGlRenderingContextBase::TEXTURE_2D)?;
      b.constant("texture", &texture)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): NEW.
