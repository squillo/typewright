//! `read_member_fn`: one method of a marker's `Ex` impl, as a `HandMember`.
//!
//! The three shapes of `src/rust`, and only them:
//! - a CALL: `fn m(&self, a: &Ex<'s, A>, ..) -> Result<Ex<'s, R>, _> { ..; self.call_method("name", args, refs) }`;
//!   a parameter may also be `&dyn Given<'s, A>`, a value given where an `A` is wanted, read as `A` (`TsMap::set`);
//! - a READ: `fn m(&self) -> Result<Ex<'s, R>, _> { self.read_member("name") }`;
//! - a WRITE: `fn set_m(&self, block: &mut Block<..>, value: &Ex<'s, V>) -> Result<(), _> { block.assign_member(self, "name", value) }`.
//!
//! Anything else in a marker's impl is refused by name: a method the reader cannot read is a member the check could
//! not see, and an unseen member is one nothing proves sound.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:42:53Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that a value return is read only from a `Result` of an `Ex` (kills DG247 and DG248).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): a parameter may be `&dyn Given<'s, T>`, read as `T` (`given_argument`, before the tests), with a test.

fn ex_argument(ty: &syn::Type) -> std::option::Option<crate::hand_type::HandType> {
  match crate::syn_hand_type::syn_hand_type(ty)? {
    crate::hand_type::HandType { name, arguments } if name == "Ex" => <[crate::hand_type::HandType;
      1]>::try_from(arguments)
    .ok()
    .map(|[inner]| inner),
    _ => std::option::Option::None,
  }
}

/// `function`, a method of the impl for the marker `owner` (which names the lib interface `receiver`) in `file`.
pub fn read_member_fn(
  owner: &str,
  receiver: &str,
  function: &syn::ImplItemFn,
  file: &str,
) -> std::result::Result<crate::hand_member::HandMember, crate::dom_gen_error::DomGenError> {
  let refused = |reason: &str| crate::dom_gen_error::DomGenError::HandSource {
    file: std::string::String::from(file),
    reason: std::format!("`{owner}::{}` {reason}", function.sig.ident),
  };
  let std::option::Option::Some(syn::Expr::MethodCall(call)) =
    crate::syn_trailing_expr::syn_trailing_expr(function)
  else {
    return std::result::Result::Err(refused("does not end in a member call, read or write"));
  };
  let (access, name_at, skipped) = match (call.method.to_string().as_str(), call.args.len()) {
    ("call_method", 3) => (crate::hand_access::HandAccess::Call, 0, 0),
    ("read_member", 1) => (crate::hand_access::HandAccess::Read, 0, 0),
    ("assign_member", 3) => (crate::hand_access::HandAccess::Write, 1, 1),
    _ => return std::result::Result::Err(refused("does not end in a member call, read or write")),
  };
  let dom_name = call
    .args
    .iter()
    .nth(name_at)
    .and_then(crate::syn_string_literal::syn_string_literal)
    .ok_or_else(|| refused("does not name its member with a string literal"))?;
  let parameters = function
    .sig
    .inputs
    .iter()
    .filter_map(|input| match input {
      syn::FnArg::Typed(typed) => std::option::Option::Some(typed.ty.as_ref()),
      syn::FnArg::Receiver(_) => std::option::Option::None,
    })
    .skip(skipped)
    .map(|ty| match ty {
      syn::Type::Reference(reference) if reference.mutability.is_none() => {
        ex_argument(&reference.elem).or_else(|| given_argument(&reference.elem))
      }
      _ => std::option::Option::None,
    })
    .collect::<std::option::Option<std::vec::Vec<_>>>()
    .ok_or_else(|| refused("takes a parameter that is not `&Ex<'s, T>`"))?;
  let returned = match &function.sig.output {
    syn::ReturnType::Type(_, ty) => crate::syn_hand_type::syn_hand_type(ty),
    syn::ReturnType::Default => std::option::Option::None,
  };
  let returns = match returned.map(|result| (result.name, result.arguments.into_iter().next())) {
    std::option::Option::Some((name, std::option::Option::Some(ok)))
      if name == "Result" && ok.name == "()" =>
    {
      std::option::Option::None
    }
    std::option::Option::Some((
      name,
      std::option::Option::Some(crate::hand_type::HandType {
        name: ex,
        arguments,
      }),
    )) if name == "Result" && ex == "Ex" && arguments.len() == 1 => arguments.into_iter().next(),
    _ => {
      return std::result::Result::Err(refused(
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ));
    }
  };
  let shaped = match access {
    crate::hand_access::HandAccess::Call => returns.is_some(),
    crate::hand_access::HandAccess::Read => returns.is_some() && parameters.is_empty(),
    crate::hand_access::HandAccess::Write => returns.is_none() && parameters.len() == 1,
  };
  if !shaped {
    return std::result::Result::Err(refused(
      "has parameters or a return that its member access does not take",
    ));
  }
  std::result::Result::Ok(crate::hand_member::HandMember {
    owner: std::string::String::from(owner),
    receiver: std::string::String::from(receiver),
    rust_name: function.sig.ident.to_string(),
    dom_name,
    access,
    parameters,
    returns,
    file: std::string::String::from(file),
  })
}

/// The `T` of `dyn Given<'s, T>`: a value given where a `T` is wanted, which a parameter of the file's type `T` takes.
fn given_argument(ty: &syn::Type) -> std::option::Option<crate::hand_type::HandType> {
  let syn::Type::TraitObject(object) = ty else {
    return std::option::Option::None;
  };
  let [syn::TypeParamBound::Trait(bound)] = object.bounds.iter().collect::<std::vec::Vec<_>>()[..]
  else {
    return std::option::Option::None;
  };
  match crate::syn_segment_type::syn_segment_type(bound.path.segments.last()?)? {
    crate::hand_type::HandType { name, arguments } if name == "Given" => {
      <[crate::hand_type::HandType; 1]>::try_from(arguments)
        .ok()
        .map(|[inner]| inner)
    }
    _ => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  fn read(
    source: &str,
  ) -> std::result::Result<crate::hand_member::HandMember, std::string::String> {
    match syn::parse_str::<syn::ImplItemFn>(source) {
      std::result::Result::Ok(function) => {
        super::read_member_fn("Element", "Element", &function, "f.rs")
          .map_err(|error| error.to_string())
      }
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    }
  }

  fn named(name: &str) -> crate::hand_type::HandType {
    crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    }
  }

  #[test]
  fn the_three_shapes_are_read() {
    // Test: a call with one `&Ex` parameter, a read, and a write (its `block` skipped) are read with their access,
    // member name, parameters and return.
    // Justification: these are the only shapes `src/rust` writes; each must reach the check with the types it has.
    std::assert_eq!(
      read(
        "pub fn closest(&self, s: &Ex<'s, TsString>) -> Result<Ex<'s, Nullable<Element>>, E> { let x = 1; self.call_method(\"closest\", v, r) }"
      ),
      std::result::Result::Ok(crate::hand_member::HandMember {
        owner: std::string::String::from("Element"),
        receiver: std::string::String::from("Element"),
        rust_name: std::string::String::from("closest"),
        dom_name: std::string::String::from("closest"),
        access: crate::hand_access::HandAccess::Call,
        parameters: std::vec![named("TsString")],
        returns: std::option::Option::Some(crate::hand_type::HandType {
          name: std::string::String::from("Nullable"),
          arguments: std::vec![named("Element")]
        }),
        file: std::string::String::from("f.rs"),
      })
    );
    let read_member = read(
      "pub fn meta_key(&self) -> Result<Ex<'s, TsBoolean>, E> { self.read_member(\"metaKey\") }",
    );
    std::assert_eq!(
      read_member.as_ref().map(|member| (
        member.access,
        member.dom_name.as_str(),
        member.returns.clone()
      )),
      std::result::Result::Ok((
        crate::hand_access::HandAccess::Read,
        "metaKey",
        std::option::Option::Some(named("TsBoolean"))
      ))
    );
    let write = read(
      "pub fn set_muted<R>(&self, block: &mut Block<'s, '_, R>, value: &Ex<'s, TsBoolean>) -> Result<(), E> { block.assign_member(self, \"muted\", value) }",
    );
    std::assert_eq!(
      write.as_ref().map(|member| (
        member.access,
        member.dom_name.as_str(),
        member.parameters.clone(),
        member.returns.clone()
      )),
      std::result::Result::Ok((
        crate::hand_access::HandAccess::Write,
        "muted",
        std::vec![named("TsBoolean")],
        std::option::Option::None
      ))
    );
  }

  #[test]
  fn every_other_shape_is_refused_by_name() {
    // Test: a body ending in `;`, another method, the wrong argument count, a non-literal name, a parameter that is
    // not `&Ex` (by value, `&mut`, a bare type), a return that is not `Result<Ex<_>, _>` or `Result<(), _>` (none, a
    // bare type, an `Ex` with no argument), a read with a parameter, a call or read returning `()`, and a write
    // returning a value or taking two values are each refused, naming the method.
    // Justification: a method the reader misread would be checked as a different member, or not at all.
    for (source, reason) in [
      (
        "fn a(&self) -> Result<Ex<'s, T>, E> { self.read_member(\"a\"); }",
        "does not end in a member call, read or write",
      ),
      (
        "fn a(&self) -> Result<Ex<'s, T>, E> { self.other(\"a\") }",
        "does not end in a member call, read or write",
      ),
      (
        "fn a(&self) -> Result<Ex<'s, T>, E> { self.read_member(\"a\", b) }",
        "does not end in a member call, read or write",
      ),
      (
        "fn a(&self) -> Result<Ex<'s, T>, E> { self.call_method(\"a\", v) }",
        "does not end in a member call, read or write",
      ),
      (
        "fn a(&self) -> Result<Ex<'s, T>, E> { self.assign_member(\"a\", v) }",
        "does not end in a member call, read or write",
      ),
      (
        "fn a(&self) -> Result<Ex<'s, T>, E> { self.read_member(NAME) }",
        "does not name its member with a string literal",
      ),
      (
        "fn a(&self, b: &mut B, v: &Ex<'s, T>) -> Result<(), E> { b.assign_member(\"a\", self, v) }",
        "does not name its member with a string literal",
      ),
      (
        "fn a(&self, s: Ex<'s, T>) -> Result<Ex<'s, T>, E> { self.call_method(\"a\", v, r) }",
        "takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        "fn a(&self, s: &mut Ex<'s, T>) -> Result<Ex<'s, T>, E> { self.call_method(\"a\", v, r) }",
        "takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        "fn a(&self, s: &T) -> Result<Ex<'s, T>, E> { self.call_method(\"a\", v, r) }",
        "takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        "fn a(&self, s: &Ex<'s>) -> Result<Ex<'s, T>, E> { self.call_method(\"a\", v, r) }",
        "takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        "fn a(&self) { self.call_method(\"a\", v, r) }",
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ),
      (
        "fn a(&self) -> Ex<'s, T> { self.call_method(\"a\", v, r) }",
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ),
      (
        "fn a(&self) -> Result<Ex<'s>, E> { self.call_method(\"a\", v, r) }",
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ),
      (
        "fn a(&self) -> Result<T, E> { self.call_method(\"a\", v, r) }",
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ),
      (
        "fn a(&self) -> Option<()> { self.call_method(\"a\", v, r) }",
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ),
      (
        "fn a(&self) -> Result { self.call_method(\"a\", v, r) }",
        "does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`",
      ),
      (
        "fn a(&self, s: &Ex<'s, T>) -> Result<Ex<'s, T>, E> { self.read_member(\"a\") }",
        "has parameters or a return that its member access does not take",
      ),
      (
        "fn a(&self) -> Result<(), E> { self.read_member(\"a\") }",
        "has parameters or a return that its member access does not take",
      ),
      (
        "fn a(&self) -> Result<(), E> { self.call_method(\"a\", v, r) }",
        "has parameters or a return that its member access does not take",
      ),
      (
        "fn a(&self, b: &mut B, v: &Ex<'s, T>) -> Result<Ex<'s, T>, E> { b.assign_member(self, \"a\", v) }",
        "has parameters or a return that its member access does not take",
      ),
      (
        "fn a(&self, b: &mut B, v: &Ex<'s, T>, w: &Ex<'s, T>) -> Result<(), E> { b.assign_member(self, \"a\", v) }",
        "has parameters or a return that its member access does not take",
      ),
      (
        "fn a(&self, b: &mut B) -> Result<(), E> { b.assign_member(self, \"a\", v) }",
        "has parameters or a return that its member access does not take",
      ),
    ] {
      std::assert_eq!(
        read(source),
        std::result::Result::Err(std::format!("f.rs: `Element::a` {reason}")),
        "{source}"
      );
    }
  }

  #[test]
  fn a_value_return_is_read_only_from_a_result_of_an_ex() {
    // Test: a call returning `Option<Ex<'s, T>>` (an `Ex` in another wrapper) and one returning `Result<Box<T>, E>`
    // (another one-argument type in a `Result`) are each refused, naming the method.
    // Justification: only `Result<Ex<'s, T>, _>` is a typed-layer value; reading `T` out of any other wrapper would
    // check a return the method does not have.
    for source in [
      "fn a(&self) -> Option<Ex<'s, T>> { self.call_method(\"a\", v, r) }",
      "fn a(&self) -> Result<Box<T>, E> { self.call_method(\"a\", v, r) }",
    ] {
      std::assert_eq!(
        read(source),
        std::result::Result::Err(std::string::String::from(
          "f.rs: `Element::a` does not return `Result<Ex<'s, T>, _>` or `Result<(), _>`"
        )),
        "{source}"
      );
    }
  }
  #[test]
  fn a_given_parameter_is_read_as_its_type() {
    // Test: a call taking `value: &dyn Given<'s, T>` reads its parameter as `T`, as one taking `&Ex<'s, T>` does; a
    // `&dyn Given` with no type argument is refused as a parameter that is not `&Ex<'s, T>`.
    // Justification: `TsMap::set` takes its value as a `Given`; read as anything else, the check would compare a
    // parameter the method does not take.
    std::assert_eq!(
      read(
        "pub fn set(&self, key: &Ex<'s, TsString>, value: &dyn crate::rust::given::Given<'s, T>) -> Result<Ex<'s, T>, E> { self.call_method(\"set\", v, r) }"
      )
      .map(|member| member.parameters),
      std::result::Result::Ok(std::vec![named("TsString"), named("T")])
    );
    std::assert_eq!(
      read(
        "pub fn set(&self, value: &dyn Given<'s>) -> Result<Ex<'s, T>, E> { self.call_method(\"set\", v, r) }"
      ),
      std::result::Result::Err(std::string::String::from(
        "f.rs: `Element::set` takes a parameter that is not `&Ex<'s, T>`"
      ))
    );
  }
}
