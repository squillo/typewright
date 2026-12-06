//! The one builder of a call on the `chrome` extension API: the path is host-member consts, the global `chrome` is
//! held, so the script can never declare it.
//!
//! Revision History
//! - 2026-12-05T02:11:44Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `chrome.<path>(args)`, or the read `chrome.<path>` when `args` is `None`, typed `T`; `refs` are what the
  /// arguments read.
  pub(crate) fn chrome_call<T: crate::rust::ty::Ty>(
    &mut self,
    path: &[&'static str],
    args: std::option::Option<std::vec::Vec<crate::domain::ts_module::expr::Expr>>,
    refs: &[crate::rust::decl_ref::DeclRef],
  ) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {
    self.scope.check(refs)?;
    let chrome = self
      .scope
      .ambient(crate::domain::ts_module::host_member::CHROME)?;
    let read = path.iter().fold(
      crate::domain::ts_module::expr::Expr::ident(chrome.name().clone()),
      |object, member| {
        crate::domain::ts_module::expr::Expr::member(
          object,
          crate::domain::ts_module::member_name::MemberName::fixed(member),
        )
      },
    );
    let expr = match args {
      std::option::Option::Some(args) => crate::domain::ts_module::expr::Expr::call(read, args),
      std::option::Option::None => read,
    };
    std::result::Result::Ok(crate::rust::ex::Ex::from_parts(expr, refs.to_vec()))
  }
}
