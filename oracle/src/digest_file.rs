//! `digest_file`: read a corpus pair's `.digest` file into the model's two digests.
//!
//! The file is written by the generator: exactly two lines, `ts <digest>` then `js <digest>`, each
//! ending in a newline, nothing before, between or after. Anything else is refused by name, not
//! interpreted: a digest the oracle half-understood would compare something other than the model.
//!
//! Revision History
//! - 2026-10-23T22:35:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The model's TypeScript digest and JavaScript digest, in that order.
pub fn digest_file(
  text: &str,
) -> std::result::Result<(std::string::String, std::string::String), crate::oracle_error::OracleError>
{
  let refuse = |reason: &str| crate::oracle_error::OracleError::DigestFormat {
    reason: std::string::String::from(reason),
  };
  let body = text
    .strip_suffix('\n')
    .ok_or_else(|| refuse("the file does not end with a newline"))?;
  let mut lines = body.split('\n');
  let typescript = lines
    .next()
    .and_then(|line| line.strip_prefix("ts "))
    .ok_or_else(|| refuse("the first line is not `ts <digest>`"))?;
  let javascript = lines
    .next()
    .and_then(|line| line.strip_prefix("js "))
    .ok_or_else(|| refuse("the second line is not `js <digest>`"))?;
  if lines.next().is_some() {
    return std::result::Result::Err(refuse("there is a third line"));
  }
  std::result::Result::Ok((
    std::string::String::from(typescript),
    std::string::String::from(javascript),
  ))
}
