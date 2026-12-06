//! `install_accessors`: the accessor properties of `Element.prototype`.
//!
//! `classList` (read-only here: a browser forwards an assignment to `classList.value`, which this host does
//! not bind), one read/write accessor per row of `REFLECTED`, and the HTML sinks: `innerHTML` (a setter that
//! records, a getter that refuses) and `outerHTML` (both refuse: no shipped seam uses it), and one read/write
//! accessor per row of `ARIA_REFLECTED` (`ariaPressed`, `ariaExpanded`, ..., `role`). They are accessors on the
//! prototype, as in a browser, so an element carries no copy of any of them.
//!
//! Revision History
//! - 2026-10-24T16:55:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T21:10:00Z @AI(typewright-v1 P1): `innerHTML` and `outerHTML`, the HTML sinks.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-01T01:49:43Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): one accessor per `string | null` property of `ARIAMixin` (`ARIA_REFLECTED`), installed LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the element accessors.
pub fn install_accessors(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  let element = crate::dom::protos::entry("Element", context)?;
  crate::bind::define_accessor::define_accessor(
    &element,
    "classList",
    boa_engine::NativeFunction::from_fn_ptr(crate::dom::get_class_list::get_class_list),
    std::option::Option::None,
    context,
  )?;
  crate::bind::define_accessor::define_accessor(
    &element,
    "innerHTML",
    boa_engine::NativeFunction::from_fn_ptr(crate::dom::inner_html_get::inner_html_get),
    std::option::Option::Some(boa_engine::NativeFunction::from_fn_ptr(
      crate::dom::inner_html_set::inner_html_set,
    )),
    context,
  )?;
  crate::bind::define_accessor::define_accessor(
    &element,
    "outerHTML",
    boa_engine::NativeFunction::from_fn_ptr(crate::dom::outer_html_refuse::outer_html_refuse),
    std::option::Option::Some(boa_engine::NativeFunction::from_fn_ptr(
      crate::dom::outer_html_refuse::outer_html_refuse,
    )),
    context,
  )?;
  for (index, (property, _)) in crate::dom::reflected::REFLECTED.iter().enumerate() {
    crate::bind::define_accessor::define_accessor(
      &element,
      property,
      crate::dom::reflected_getter::reflected_getter(index),
      std::option::Option::Some(crate::dom::reflected_setter::reflected_setter(index)),
      context,
    )?;
  }
  for (index, property) in crate::dom::aria_reflected::ARIA_REFLECTED
    .iter()
    .enumerate()
  {
    crate::bind::define_accessor::define_accessor(
      &element,
      property,
      crate::dom::aria_getter::aria_getter(index),
      std::option::Option::Some(crate::dom::aria_setter::aria_setter(index)),
      context,
    )?;
  }
  std::result::Result::Ok(())
}
