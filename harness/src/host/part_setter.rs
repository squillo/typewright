//! `part_setter`: the setter of one `location` property, as a native function.
//!
//! It captures the index of its part in `LocationPart::ALL`. The setter of `href` records a navigation
//! (`location.href = url`). The setter of every other part throws, because assigning `hash`, `search`,
//! `pathname` or `host` is a navigation this host does not model, and ignoring it would leave a script
//! believing the page moved.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(typewright-v1 P1): NEW (split out of the first draft's `part_accessor`).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The setter for the part at `index` of `LocationPart::ALL`.
pub fn part_setter(index: usize) -> boa_engine::NativeFunction {
  boa_engine::NativeFunction::from_copy_closure_with_captures(
    |this, arguments, index: &usize, context| {
      let part = crate::host::location_part::LocationPart::ALL[*index];
      if part != crate::host::location_part::LocationPart::Href {
        return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
          "assigning `location.{}` is not bound by this host (assign `location.href` instead)",
          part.name()
        )));
      }
      let target = crate::bind::arg_string::arg_string(arguments, 0, context)?;
      crate::host::navigate::navigate(
        this,
        typewright::domain::vectors::host::navigation_api::NavigationApi::HrefSet,
        &target,
        context,
      )?;
      std::result::Result::Ok(boa_engine::JsValue::undefined())
    },
    index,
  )
}
