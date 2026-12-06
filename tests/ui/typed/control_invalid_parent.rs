//! A finished control accepts no unchecked insertion context.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): A finished control accepts no unchecked insertion context.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid<'s>(control: Control<'s>, parent: &typewright::rust::ex::Ex<'s, typewright::rust::element::Element>) {
    let _ = control.append_to_body(parent);
}
fn main() {}
