//! `read_one`: one requested read as a `ReadRow`.
//!
//! Revision History
//! - 2026-10-23T15:02:48Z @AI(PRD-875-EXT P1): NEW.

/// Reads `path` from the global object, strictly.
pub fn read_one(
  context: &mut boa_engine::Context,
  path: &typewright::domain::vectors::global_path::GlobalPath,
) -> std::result::Result<
  typewright::domain::vectors::read_row::ReadRow,
  crate::harness_error::HarnessError,
> {
  let found = crate::walk_path::walk_path(path, context).map_err(|error| {
    crate::harness_error::HarnessError::ScriptFailed {
      stage: std::format!("read {path}"),
      message: crate::describe_error::describe_error(&error, context),
    }
  })?;
  let value = crate::from_js::from_js(&found, context).map_err(|reason| {
    crate::harness_error::HarnessError::UnreadableValue {
      path: path.to_string(),
      reason,
    }
  })?;
  std::result::Result::Ok(typewright::domain::vectors::read_row::ReadRow {
    path: path.clone(),
    value,
  })
}
