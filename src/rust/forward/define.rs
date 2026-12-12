//! `Block::define`: the body of a forward function, printed where it is given as a hoisted declaration.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `function name(params): R { body }`: gives the forward function `forward` its body, the arrow `body` the block
  /// built, and returns the defined function. The handle is consumed, so a function is defined once; the declaration
  /// is printed here and hoisted, so the arrows built before it that call it find it.
  ///
  /// # Errors
  ///
  /// `ForwardNotTopLevel` inside a function or an `if`; `ForwardBody` when `body` is not an arrow (a name that holds
  /// one included); `ForwardRunsEarly` when a top-level statement written since `forward` could run code, which is
  /// anything but a `const` holding an arrow or another forward function's declaration; `OutOfScope` when the body
  /// reads a declaration whose scope has closed.
  pub fn define<T: crate::rust::forward_signature::ForwardSignature>(
    &mut self,
    forward: super::ForwardFn<'s, T>,
    body: &crate::rust::ex::Ex<'s, T>,
  ) -> std::result::Result<crate::rust::var::Var<'s, T>, crate::error::build_error::BuildError> {
    let ident = std::string::String::from(forward.name.as_str());
    if !self.scope.at_top_level() {
      return std::result::Result::Err(crate::error::build_error::BuildError::ForwardNotTopLevel {
        ident,
      });
    }
    let std::option::Option::Some(declared) =
      super::function_of::function_of(forward.name, body.expr())
    else {
      return std::result::Result::Err(crate::error::build_error::BuildError::ForwardBody {
        ident,
      });
    };
    if !self
      .statements()
      .iter()
      .skip(forward.start)
      .all(super::runs_no_code::runs_no_code)
    {
      return std::result::Result::Err(crate::error::build_error::BuildError::ForwardRunsEarly {
        ident,
      });
    }
    self.push(
      crate::domain::ts_module::stmt::Stmt::Function(declared),
      body.refs(),
    )?;
    self.scope.close_forward(forward.id);
    std::result::Result::Ok(forward.function)
  }
}
