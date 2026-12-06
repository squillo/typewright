//! Test: a dictionary's setter takes a value of its member's type only.
//! Justification: `GPUBufferDescriptor.mappedAtCreation` is `boolean`; a `number` there is an object TypeScript
//! refuses as a `GPUBufferDescriptor`, so the setter must not accept it.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let descriptor =
        typewright::rust::dom::webgpu::gpu_buffer_descriptor::GpuBufferDescriptor::new(
          &b.number(4.0),
          &b.number(1.0),
        )
        .mapped_at_creation(&b.number(1.0))
        .build()?;
      b.constant("descriptor", &descriptor)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-23T07:03:47Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): NEW.
