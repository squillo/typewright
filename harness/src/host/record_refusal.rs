//! `record_refusal`: append a refusal row (strings) to the registry's refusal list.
//!
//! The row is the refusal's kind followed by its fields, all text; `read_refusals` turns the list back into the
//! core's closed `Refusal` set at the end of the run. A refusal says the script asked for something the host
//! declined: it never changes what the script sees by itself (the caller decides that), it only makes the
//! decline visible in the outcome, where a vector must name it.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Appends `cells` (the kind, then its fields) to the refusal list.
pub fn record_refusal(
  cells: &[&str],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<()> {
  let list = boa_engine::object::builtins::JsArray::from_object(crate::host::registry::entry(
    "refusals", context,
  )?)?;
  let row = boa_engine::object::builtins::JsArray::from_iter(
    cells
      .iter()
      .map(|cell| boa_engine::JsValue::from(boa_engine::JsString::from(*cell))),
    context,
  );
  list.push(row, context)?;
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn rows_are_appended_in_order_with_their_cells_untouched() -> boa_engine::JsResult<()> {
    // Test: two rows, one with an empty cell and one with non-ASCII text, read back from the registry as the
    // same cells in the order recorded.
    // Justification: `read_refusals` trusts the cell order (kind, then fields); a recorder that reordered,
    // trimmed or dropped an empty cell would corrupt every refusal downstream.
    let mut world = crate::test_world::world();
    super::record_refusal(&["unscripted_fetch", "GET", ""], &mut world.context)?;
    super::record_refusal(&["unimplemented_host_api", "café ☃"], &mut world.context)?;
    std::assert_eq!(
      crate::test_world::registry_rows("refusals", &mut world.context),
      std::vec![
        std::vec!["unscripted_fetch", "GET", ""],
        std::vec!["unimplemented_host_api", "café ☃"],
      ]
    );
    std::result::Result::Ok(())
  }
}
