//! `read_es_surface`: the hand ES markers' spellings and constructors, read with `syn`.
//!
//! Read from the files of `src/rust/es/` only, at their top level, as `read_hand_surface` reads:
//! - `impl Ty for M`: `M` must be the naming rule's name for a type of the ES lib's model, or the file is refused
//!   (a type there that names none would be a marker no fact checks); its `spelling`, when it is
//!   `Ok(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new("Name")?)?)))`, gives `Name`;
//! - `impl .. Block<..>`: each method that ends in `self.global_construct("Class", args, refs)` is a constructor, its
//!   parameters each `&Ex<'s, T>` and its return `Result<Ex<'s, C>, _>`, or the file is refused.
//!
//! Revision History
//! - 2026-12-24T21:17:44Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.

fn argument<'e>(expr: &'e syn::Expr, function: &str) -> std::option::Option<&'e syn::Expr> {
  match expr {
    syn::Expr::Call(call)
      if crate::syn_path_end::syn_path_end(&call.func).as_deref()
        == std::option::Option::Some(function) =>
    {
      call.args.first()
    }
    _ => std::option::Option::None,
  }
}

fn tried(expr: &syn::Expr) -> std::option::Option<&syn::Expr> {
  match expr {
    syn::Expr::Try(tried) => std::option::Option::Some(&tried.expr),
    _ => std::option::Option::None,
  }
}

fn named(spelling: &syn::ImplItemFn) -> std::option::Option<std::string::String> {
  let body = crate::syn_trailing_expr::syn_trailing_expr(spelling)?;
  let named = argument(argument(argument(body, "Ok")?, "plain")?, "Named")?;
  let ident = argument(tried(named)?, "new")?;
  crate::syn_string_literal::syn_string_literal(argument(tried(ident)?, "new")?)
}

fn constructor(
  function: &syn::ImplItemFn,
  file: &str,
) -> std::result::Result<
  std::option::Option<crate::hand_constructor::HandConstructor>,
  crate::dom_gen_error::DomGenError,
> {
  let std::option::Option::Some(syn::Expr::MethodCall(call)) =
    crate::syn_trailing_expr::syn_trailing_expr(function)
  else {
    return std::result::Result::Ok(std::option::Option::None);
  };
  if call.method != "global_construct" {
    return std::result::Result::Ok(std::option::Option::None);
  }
  let refused = |reason: &str| crate::dom_gen_error::DomGenError::HandSource {
    file: std::string::String::from(file),
    reason: std::format!("`Block::{}` {reason}", function.sig.ident),
  };
  let class = call
    .args
    .first()
    .and_then(crate::syn_string_literal::syn_string_literal)
    .ok_or_else(|| refused("does not name its class with a string literal"))?;
  let ex = |ty: &syn::Type| match crate::syn_hand_type::syn_hand_type(ty)? {
    crate::hand_type::HandType { name, arguments } if name == "Ex" => <[crate::hand_type::HandType;
      1]>::try_from(arguments)
    .ok()
    .map(|[inner]| inner),
    _ => std::option::Option::None,
  };
  let parameters = function
    .sig
    .inputs
    .iter()
    .filter_map(|input| match input {
      syn::FnArg::Typed(typed) => std::option::Option::Some(typed.ty.as_ref()),
      syn::FnArg::Receiver(_) => std::option::Option::None,
    })
    .map(|ty| match ty {
      syn::Type::Reference(reference) if reference.mutability.is_none() => ex(&reference.elem),
      _ => std::option::Option::None,
    })
    .collect::<std::option::Option<std::vec::Vec<_>>>()
    .ok_or_else(|| refused("takes a parameter that is not `&Ex<'s, T>`"))?;
  let returned = match &function.sig.output {
    syn::ReturnType::Type(_, ty) => crate::syn_hand_type::syn_hand_type(ty),
    syn::ReturnType::Default => std::option::Option::None,
  };
  let constructs = match returned {
    std::option::Option::Some(crate::hand_type::HandType { name, arguments })
      if name == "Result" =>
    {
      arguments.into_iter().next().and_then(|ok| match ok {
        crate::hand_type::HandType { name, arguments } if name == "Ex" => {
          <[crate::hand_type::HandType; 1]>::try_from(arguments)
            .ok()
            .map(|[inner]| inner)
        }
        _ => std::option::Option::None,
      })
    }
    _ => std::option::Option::None,
  }
  .ok_or_else(|| refused("does not return `Result<Ex<'s, T>, _>`"))?;
  std::result::Result::Ok(std::option::Option::Some(
    crate::hand_constructor::HandConstructor {
      rust_name: function.sig.ident.to_string(),
      class,
      parameters,
      constructs,
      file: std::string::String::from(file),
    },
  ))
}

/// The ES surface of `sources` (each a crate-relative path under `src/rust/es/` and its text), with `es_names` mapping
/// each Rust type name the naming rule gives a type of the ES lib's model to that type.
pub fn read_es_surface(
  sources: &[(std::string::String, std::string::String)],
  es_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::result::Result<crate::es_surface::EsSurface, crate::dom_gen_error::DomGenError> {
  let mut surface = crate::es_surface::EsSurface::default();
  for (file, text) in sources {
    let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::HandSource {
      file: file.clone(),
      reason,
    };
    let parsed =
      syn::parse_file(text).map_err(|error| refused(std::format!("does not parse: {error}")))?;
    for item in &parsed.items {
      let syn::Item::Impl(block) = item else {
        continue;
      };
      let std::option::Option::Some(subject) = crate::syn_hand_type::syn_hand_type(&block.self_ty)
      else {
        continue;
      };
      let implemented = block
        .trait_
        .as_ref()
        .and_then(|(_, path, _)| path.segments.last())
        .map(|segment| segment.ident.to_string());
      let functions = block.items.iter().filter_map(|item| match item {
        syn::ImplItem::Fn(function) => std::option::Option::Some(function),
        _ => std::option::Option::None,
      });
      match implemented.as_deref() {
        std::option::Option::Some("Ty") => {
          if !es_names.contains_key(&subject.name) {
            return std::result::Result::Err(refused(std::format!(
              "`impl Ty for {}` names no type of the ES lib's model",
              subject.name
            )));
          }
          if let std::option::Option::Some(name) = functions
            .filter(|function| function.sig.ident == "spelling")
            .find_map(named)
          {
            surface.spellings.insert(subject.name.clone(), name);
          }
        }
        std::option::Option::None if subject.name == "Block" => {
          for function in functions {
            if let std::option::Option::Some(constructor) = constructor(function, file)? {
              surface.constructors.push(constructor);
            }
          }
        }
        _ => {}
      }
    }
  }
  std::result::Result::Ok(surface)
}

#[cfg(test)]
mod tests {
  fn read(
    files: &[(&str, &str)],
  ) -> std::result::Result<crate::es_surface::EsSurface, std::string::String> {
    let sources: std::vec::Vec<(std::string::String, std::string::String)> = files
      .iter()
      .map(|(path, text)| {
        (
          std::string::String::from(*path),
          std::string::String::from(*text),
        )
      })
      .collect();
    let names = std::collections::BTreeMap::from([
      (
        std::string::String::from("Error"),
        std::string::String::from("Error"),
      ),
      (
        std::string::String::from("RegExp"),
        std::string::String::from("RegExp"),
      ),
    ]);
    super::read_es_surface(&sources, &names).map_err(|error| error.to_string())
  }

  const ERROR: &str = "
    pub enum Error {}
    impl crate::rust::ty::Ty for Error { fn spelling() -> Result<S, E> { std::result::Result::Ok(crate::rust::spelling::Spelling::plain(crate::domain::ts_module::types::TsType::Named(crate::domain::ts_module::type_name::TypeName::new(crate::domain::js_literal::js_ident::JsIdent::new(\"Error\")?)?))) } }
    impl crate::rust::ty::Ty for RegExp { fn spelling() -> Result<S, E> { Ok(Spelling::plain(TsType::String)) } }
    impl crate::rust::seal::Seal for Error {}
    impl<'s, 'b, R: Ty, At: Place> crate::rust::block::Block<'s, 'b, R, At> {
      pub fn new_error(&mut self, message: &crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::es::error::Error>, E> {
        self.global_construct(\"Error\", std::vec![message.expr().clone()], message.refs())
      }
      pub fn other(&mut self) -> u8 { self.count() }
      pub fn plain(&mut self) {}
    }
    impl<'s> crate::rust::ex::Ex<'s, Error> { pub fn message(&self) -> R { self.read_member(\"message\") } }
  ";

  #[test]
  fn a_named_spelling_and_a_constructor_are_read_and_nothing_else() {
    // Test: `Error`'s `Named` spelling gives `Error` and `RegExp`'s spelling of another `TsType` gives nothing;
    // `new_error` is a constructor of the class `Error`, taking a `TsString` and constructing an `Error`; a `Block`
    // method that ends in another call, one with no trailing expression, a `Seal` impl and an `Ex` impl are not read.
    // Justification: the spelling and the constructor are the facts only an ES marker has; a spelling misread would
    // pass one that names another type, and a constructor missed would leave the class it reads unchecked.
    let surface = read(&[("src/rust/es/error.rs", ERROR)]);
    std::assert_eq!(
      surface,
      std::result::Result::Ok(crate::es_surface::EsSurface {
        spellings: std::collections::BTreeMap::from([(
          std::string::String::from("Error"),
          std::string::String::from("Error")
        )]),
        constructors: std::vec![crate::hand_constructor::HandConstructor {
          rust_name: std::string::String::from("new_error"),
          class: std::string::String::from("Error"),
          parameters: std::vec![crate::hand_type::HandType {
            name: std::string::String::from("TsString"),
            arguments: std::vec::Vec::new(),
          }],
          constructs: crate::hand_type::HandType {
            name: std::string::String::from("Error"),
            arguments: std::vec::Vec::new(),
          },
          file: std::string::String::from("src/rust/es/error.rs"),
        }],
      })
    );
  }

  #[test]
  fn a_spelling_short_of_the_named_shape_gives_no_name() {
    // Test: each spelling that stops short of `Ok(plain(Named(new(new("Error")?)?)))` (no `Ok`, no `plain`, no
    // `Named`, a `Named` not of a `?`, an inner `new` not of a `?`, a name that is no string literal, a body ending in
    // `;`) gives no name.
    // Justification: only the one shape names the type the marker is spelled as; reading any other as a name would
    // let a marker spelled as something else pass its spelling fact.
    for body in [
      "Some(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new(\"Error\")?)?)))",
      "Ok(Spelling::other(TsType::Named(TypeName::new(JsIdent::new(\"Error\")?)?)))",
      "Ok(Spelling::plain(TsType::Dom(TypeName::new(JsIdent::new(\"Error\")?)?)))",
      "Ok(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new(\"Error\")?))))",
      "Ok(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new(\"Error\"))?)))",
      "Ok(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new(ERROR)?)?)))",
      "Ok(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new(\"Error\")?)?)));",
    ] {
      let source = std::format!("impl Ty for Error {{ fn spelling() -> R {{ {body} }} }}");
      std::assert_eq!(
        read(&[("src/rust/es/error.rs", &source)]).map(|surface| surface.spellings),
        std::result::Result::Ok(std::collections::BTreeMap::new()),
        "{body}"
      );
    }
  }

  #[test]
  fn a_shape_the_reader_cannot_read_is_refused_naming_its_file() {
    // Test: a file that does not parse, a `Ty` impl for a name the ES lib's model does not hold, and a constructor
    // whose class is no string literal, that takes a value or a `&mut Ex`, or that returns no `Result<Ex<'s, T>, _>`,
    // are each refused with their file.
    // Justification: an ES marker or constructor skipped instead of refused is a fact the check never sees, which it
    // would then report as agreeing by its absence.
    let block =
      |method: &str| std::format!("impl<'s, 'b, R, At> Block<'s, 'b, R, At> {{ {method} }}");
    for (source, expected) in [
      (std::string::String::from("fn"), "e.rs: does not parse"),
      (
        std::string::String::from("impl Ty for Errors { fn spelling() -> R { f() } }"),
        "e.rs: `impl Ty for Errors` names no type of the ES lib's model",
      ),
      (
        block(
          "pub fn new_error(&mut self) -> Result<Ex<'s, Error>, E> { self.global_construct(CLASS, v, r) }",
        ),
        "e.rs: `Block::new_error` does not name its class with a string literal",
      ),
      (
        block(
          "pub fn new_error(&mut self, m: Ex<'s, TsString>) -> Result<Ex<'s, Error>, E> { self.global_construct(\"Error\", v, r) }",
        ),
        "e.rs: `Block::new_error` takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        block(
          "pub fn new_error(&mut self, m: &mut Ex<'s, TsString>) -> Result<Ex<'s, Error>, E> { self.global_construct(\"Error\", v, r) }",
        ),
        "e.rs: `Block::new_error` takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        block(
          "pub fn new_error(&mut self, m: &Var<'s, TsString>) -> Result<Ex<'s, Error>, E> { self.global_construct(\"Error\", v, r) }",
        ),
        "e.rs: `Block::new_error` takes a parameter that is not `&Ex<'s, T>`",
      ),
      (
        block(
          "pub fn new_error(&mut self) -> Ex<'s, Error> { self.global_construct(\"Error\", v, r) }",
        ),
        "e.rs: `Block::new_error` does not return `Result<Ex<'s, T>, _>`",
      ),
      (
        block(
          "pub fn new_error(&mut self) -> Result<Var<'s, Error>, E> { self.global_construct(\"Error\", v, r) }",
        ),
        "e.rs: `Block::new_error` does not return `Result<Ex<'s, T>, _>`",
      ),
      (
        block("pub fn new_error(&mut self) { self.global_construct(\"Error\", v, r) }"),
        "e.rs: `Block::new_error` does not return `Result<Ex<'s, T>, _>`",
      ),
    ] {
      match read(&[("e.rs", &source)]) {
        std::result::Result::Err(error) => std::assert!(error.starts_with(expected), "{error}"),
        std::result::Result::Ok(surface) => std::panic!("{expected}: read {surface:?}"),
      }
    }
  }
}
