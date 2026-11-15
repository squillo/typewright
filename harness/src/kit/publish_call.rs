//! `publish_call`: a call of the host's `publish` global, as an expression.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(PRD-875-EXT TW-12): NEW.

/// `publish(args...)`: a call to the host's publish global (the one spelling,
/// `typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL`) with exactly the arguments
/// given. `set_global` calls it with a name and a value; a test of a bad name or a missing argument calls
/// it directly, so it can pass what `set_global` forbids.
pub fn publish_call(
  args: std::vec::Vec<typewright::domain::ts_module::expr::Expr>,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, typewright::examples::l0::Failure>
{
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::call(
    typewright::examples::l0::id(
      typewright::domain::vectors::host::publish_global::PUBLISH_GLOBAL,
    )?,
    args,
  ))
}
