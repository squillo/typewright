//! `caught`: run statements so that what they throw can be observed.
//!
//! Revision History
//! - 2026-11-15T07:30:00Z @AI(typewright-v1 TW-12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Promise.resolve().then(() => { body }).catch((e) => { handler });`: runs `body`, and `handler` (which
/// sees the thrown value as `e`) if it throws. The throw is observed through a promise, so the run does not
/// end there and what a failed call left behind can still be published and read.
pub fn caught(
  body: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
  handler: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, typewright::examples::l0::Failure>
{
  let resolved = typewright::examples::l0::call(
    typewright::examples::l0::id("Promise")?,
    "resolve",
    std::vec![],
  )?;
  let ran = typewright::examples::l0::call(
    resolved,
    "then",
    std::vec![typewright::examples::l0::arrow(
      std::vec![],
      std::option::Option::None,
      body
    )?],
  )?;
  let on_throw = typewright::examples::l0::arrow(
    std::vec![("e", std::option::Option::None)],
    std::option::Option::None,
    handler,
  )?;
  std::result::Result::Ok(typewright::examples::l0::run(
    typewright::examples::l0::call(ran, "catch", std::vec![on_throw])?,
  ))
}
