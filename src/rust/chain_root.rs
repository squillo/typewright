//! `chain_root`: a link built on a handle, with the link on the handle itself made optional: the `?.` that `chain`
//! prints.
//!
//! A link is a member read, an index read or a call, built on the handle or on another link: `v.trim().length` is a
//! member of a call of a member of `v`. Following each link's object, or its callee, down to the handle finds the root
//! link, the one built on the handle itself. That link becomes optional (`v?.trim`) and every link above it is rebuilt
//! as it was, so it belongs to the same chain and is skipped with it (`v?.trim().length`). A method call is a call of a
//! member, so `v.m(a)` gives `v?.m(a)`, and the method keeps `v` as its `this`. A link that is already optional is
//! followed the same way. Anything else on the way down has no `?.` form and gives `None`: an operator, a conditional,
//! an assertion, a literal, a name other than the handle's, and the handle alone, which is no link at all.
//!
//! Revision History
//! - 2026-12-31T15:40:04Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

/// `value` with its link on `root` made optional, or `None` when `value` is not a chain of links down to `root`.
pub(crate) fn chain_root(
  value: &crate::domain::ts_module::expr::Expr,
  root: &crate::domain::js_literal::name::Name,
) -> std::option::Option<crate::domain::ts_module::expr::Expr> {
  type Expr = crate::domain::ts_module::expr::Expr;
  type Reference = crate::domain::ts_module::reference::Reference;
  match value {
    Expr::Reference(Reference::Member { object, property }) => {
      if is_root(object, root) {
        let link = Expr::optional_member((**object).clone(), property.clone());
        std::option::Option::Some(link)
      } else {
        chain_root(object, root).map(|inner| Expr::member(inner, property.clone()))
      }
    }
    Expr::Reference(Reference::Index { object, key }) => {
      if is_root(object, root) {
        let link = Expr::optional_index((**object).clone(), key.clone());
        std::option::Option::Some(link)
      } else {
        chain_root(object, root).map(|inner| Expr::index(inner, key.clone()))
      }
    }
    Expr::Call { callee, args } => {
      if is_root(callee, root) {
        let link = Expr::optional_call_with((**callee).clone(), args.clone());
        std::option::Option::Some(link)
      } else {
        chain_root(callee, root).map(|inner| Expr::call_with(inner, args.clone()))
      }
    }
    Expr::OptionalMember { object, property } => {
      chain_root(object, root).map(|inner| Expr::optional_member(inner, property.clone()))
    }
    Expr::OptionalIndex { object, key } => {
      chain_root(object, root).map(|inner| Expr::optional_index(inner, key.clone()))
    }
    Expr::OptionalCall { callee, args } => {
      chain_root(callee, root).map(|inner| Expr::optional_call_with(inner, args.clone()))
    }
    _ => std::option::Option::None,
  }
}

/// Whether `value` is a read of the name `root` itself.
fn is_root(
  value: &crate::domain::ts_module::expr::Expr,
  root: &crate::domain::js_literal::name::Name,
) -> bool {
  match value {
    crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Name(name),
    ) => name == root,
    _ => false,
  }
}

#[cfg(test)]
mod tests {
  type Expr = crate::domain::ts_module::expr::Expr;
  type Name = crate::domain::js_literal::name::Name;
  type Failure = std::boxed::Box<dyn std::error::Error>;

  fn name(text: &str) -> std::result::Result<Name, Failure> {
    std::result::Result::Ok(crate::domain::js_literal::js_ident::JsIdent::new(text)?.into())
  }

  fn member(
    text: &str,
  ) -> std::result::Result<crate::domain::ts_module::member_name::MemberName, Failure> {
    std::result::Result::Ok(crate::domain::ts_module::member_name::MemberName::new(
      text,
    )?)
  }

  fn key(handle: &Name) -> crate::domain::ts_module::index_key::IndexKey {
    crate::domain::ts_module::index_key::IndexKey::computed(Expr::ident(handle.clone()))
  }

  #[test]
  fn each_link_on_the_root_becomes_its_optional_form() -> std::result::Result<(), Failure> {
    // Test: a member of the root becomes an optional member, an index of it an optional index, a call of it an optional
    // call, and a method call on it a call of an optional member, with the property, key, method and arguments kept.
    // Justification: these are the four links `chain` builds `x?.a`, `x?.[i]`, `f?.(a)` and `x?.m(a)` from; a link
    // left plain would throw on a missing value instead of giving `undefined`.
    let root = name("v")?;
    let at = name("at")?;
    let handle = Expr::ident(root.clone());
    let one = Expr::number(1.0);
    std::assert_eq!(
      super::chain_root(&Expr::member(handle.clone(), member("url")?), &root),
      std::option::Option::Some(Expr::optional_member(handle.clone(), member("url")?))
    );
    std::assert_eq!(
      super::chain_root(&Expr::index(handle.clone(), key(&at)), &root),
      std::option::Option::Some(Expr::optional_index(handle.clone(), key(&at)))
    );
    std::assert_eq!(
      super::chain_root(&Expr::call(handle.clone(), std::vec![one.clone()]), &root),
      std::option::Option::Some(Expr::optional_call(handle.clone(), std::vec![one.clone()]))
    );
    std::assert_eq!(
      super::chain_root(
        &Expr::method_call(
          handle.clone(),
          member("startsWith")?,
          std::vec![one.clone()]
        ),
        &root
      ),
      std::option::Option::Some(Expr::call(
        Expr::optional_member(handle, member("startsWith")?),
        std::vec![one]
      ))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn only_the_root_link_is_optional_and_the_links_above_it_are_kept()
  -> std::result::Result<(), Failure> {
    // Test: `v.trim().length` gives `v?.trim().length`: the member on the root is optional, and the call and the
    // member above it are rebuilt plain; `v.a?.b`, already optional above the root, gives `v?.a?.b`.
    // Justification: one `?.` at the root skips the whole chain when the value is missing; a `?.` on an outer link
    // instead would read the inner links of a missing value and throw.
    let root = name("v")?;
    let handle = Expr::ident(root.clone());
    let trimmed = Expr::method_call(handle.clone(), member("trim")?, std::vec::Vec::new());
    std::assert_eq!(
      super::chain_root(&Expr::member(trimmed, member("length")?), &root),
      std::option::Option::Some(Expr::member(
        Expr::call(
          Expr::optional_member(handle.clone(), member("trim")?),
          std::vec::Vec::new()
        ),
        member("length")?
      ))
    );
    std::assert_eq!(
      super::chain_root(
        &Expr::optional_member(Expr::member(handle.clone(), member("a")?), member("b")?),
        &root
      ),
      std::option::Option::Some(Expr::optional_member(
        Expr::optional_member(handle, member("a")?),
        member("b")?
      ))
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn what_is_not_a_chain_of_links_down_to_the_root_has_none() -> std::result::Result<(), Failure> {
    // Test: the root alone, an operator on it, a member of another name, a method call on another name that reads the
    // root as its argument, and a member of a conditional on the root each give `None`.
    // Justification: none of these has a `?.` form that skips on the root's value; giving one would print a program
    // that reads a missing value or tests the wrong one.
    let root = name("v")?;
    let handle = Expr::ident(root.clone());
    let other = Expr::ident(name("other")?);
    let sum = Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      handle.clone(),
      Expr::number(1.0),
    );
    let chosen = Expr::conditional(Expr::boolean(true), handle.clone(), other.clone());
    for value in [
      handle.clone(),
      sum,
      Expr::member(other.clone(), member("url")?),
      Expr::method_call(other, member("startsWith")?, std::vec![handle]),
      Expr::member(chosen, member("url")?),
    ] {
      std::assert_eq!(
        super::chain_root(&value, &root),
        std::option::Option::None,
        "{value:?}"
      );
    }
    std::result::Result::Ok(())
  }
}
