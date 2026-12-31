//! `read_es_surface`: the hand ES markers' spellings and constructors, read with `syn`.
//!
//! Read from the files of `src/rust/es/` only, at their top level, as `read_hand_surface` reads:
//! - `impl Ty for M`: `M` must be the naming rule's name for a type of the ES lib's model, or the file is refused
//!   (a type there that names none would be a marker no fact checks); its `spelling`, when it is
//!   `Ok(Spelling::plain(TsType::Named(TypeName::new(JsIdent::new("Name")?)?)))`, gives `Name`;
//! - `impl .. Block<..>`: each method that ends in `self.global_construct("Class", args, refs)` is a constructor, its
//!   parameters each `&Ex<'s, T>` and its return `Result<Ex<'s, C>, _>`, or the file is refused.
//! - a generic marker's `spelling`, `<T as Ty>::spelling()?.try_map(|value| { let name = JsIdent::new("Map")?; ..;
//!   Ok(TsType::Generic(GenericType::new(name, vec![TsType::String, value])?)) })`, gives its class and arguments
//!   (`generic`): the closure's parameter is the marker's type parameter `T`, and `TsType::String`, `Number` and `Boolean`
//!   are the keyword markers; any other shape gives no spelling;
//! - `type A<T> = …;`: an alias of any file; each constructor's parameter and result types are read through it
//!   (`expand_hand_alias`), so `new_promise` may name its executor `PromiseExecutor<T>`.
//!
//! Revision History
//! - 2026-12-24T21:17:44Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): a constructor records its type parameters' names.
//! - 2026-12-28T18:55:12Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): each file's type aliases are read first, and each constructor's parameter and result types are expanded through them (`expand_hand_alias`); a test appended last.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): a generic marker's spelling is read into `generic_spellings` (`generic` and `generic_argument`, appended last), with a test.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): a generic spelling records the constraints its type parameters meet by their bounds (`met`, appended last); a test, appended last.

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
      type_parameters: function
        .sig
        .generics
        .type_params()
        .map(|parameter| parameter.ident.to_string())
        .collect(),
    },
  ))
}

/// The ES surface of `sources` (each a crate-relative path under `src/rust/es/` and its text), with `es_names` mapping
/// each Rust type name the naming rule gives a type of the ES lib's model to that type.
pub fn read_es_surface(
  sources: &[(std::string::String, std::string::String)],
  es_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::result::Result<crate::es_surface::EsSurface, crate::dom_gen_error::DomGenError> {
  let parsed = sources
    .iter()
    .map(|(file, text)| {
      syn::parse_file(text)
        .map(|parsed| (file, parsed))
        .map_err(|error| crate::dom_gen_error::DomGenError::HandSource {
          file: file.clone(),
          reason: std::format!("does not parse: {error}"),
        })
    })
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
  let aliases: std::collections::BTreeMap<_, _> = parsed
    .iter()
    .flat_map(|(_, parsed)| &parsed.items)
    .filter_map(|item| match item {
      syn::Item::Type(alias) => crate::syn_hand_type::syn_hand_type(&alias.ty).map(|aliased| {
        let parameters = alias
          .generics
          .type_params()
          .map(|parameter| parameter.ident.to_string())
          .collect::<std::vec::Vec<_>>();
        (alias.ident.to_string(), (parameters, aliased))
      }),
      _ => std::option::Option::None,
    })
    .collect();
  let expand =
    |hand: &crate::hand_type::HandType| crate::expand_hand_alias::expand_hand_alias(hand, &aliases);
  let mut surface = crate::es_surface::EsSurface::default();
  for (file, parsed) in &parsed {
    let refused = |reason: std::string::String| crate::dom_gen_error::DomGenError::HandSource {
      file: std::string::String::clone(file),
      reason,
    };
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
          let spelling = functions
            .filter(|function| function.sig.ident == "spelling")
            .collect::<std::vec::Vec<_>>();
          if let std::option::Option::Some(name) = spelling.iter().copied().find_map(named) {
            surface.spellings.insert(subject.name.clone(), name);
          } else if let std::option::Option::Some(generic) = spelling
            .iter()
            .find_map(|function| generic(function, block))
          {
            surface
              .generic_spellings
              .insert(subject.name.clone(), generic);
          }
        }
        std::option::Option::None if subject.name == "Block" => {
          for function in functions {
            if let std::option::Option::Some(constructor) = constructor(function, file)? {
              surface
                .constructors
                .push(crate::hand_constructor::HandConstructor {
                  parameters: constructor.parameters.iter().map(expand).collect(),
                  constructs: expand(&constructor.constructs),
                  ..constructor
                });
            }
          }
        }
        _ => {}
      }
    }
  }
  std::result::Result::Ok(surface)
}

/// A keyword marker for `TsType::String`, `Number` or `Boolean`, the marker's type parameter `T` for `value`, the
/// closure's own parameter, or nothing.
fn generic_argument(
  element: &syn::Expr,
  value: &syn::Ident,
  parameter: &str,
) -> std::option::Option<crate::hand_type::HandType> {
  let syn::Expr::Path(path) = element else {
    return std::option::Option::None;
  };
  let named = |name: &str| crate::hand_type::HandType {
    name: std::string::String::from(name),
    arguments: std::vec::Vec::new(),
  };
  if path.path.is_ident(value) {
    return std::option::Option::Some(named(parameter));
  }
  let segments: std::vec::Vec<std::string::String> = path
    .path
    .segments
    .iter()
    .map(|segment| segment.ident.to_string())
    .collect();
  match segments
    .iter()
    .rev()
    .take(2)
    .map(std::string::String::as_str)
    .collect::<std::vec::Vec<_>>()[..]
  {
    ["String", "TsType"] => std::option::Option::Some(named("TsString")),
    ["Number", "TsType"] => std::option::Option::Some(named("TsNumber")),
    ["Boolean", "TsType"] => std::option::Option::Some(named("TsBoolean")),
    _ => std::option::Option::None,
  }
}

/// The class and arguments of a generic marker's `spelling`, `<T as Ty>::spelling()?.try_map(|value| { .. })`, where
/// `block` is the marker's `impl Ty` (`impl<T: Ty> Ty for TsMap<T>`), whose type parameters are the marker's, or nothing
/// for any other shape.
fn generic(
  spelling: &syn::ImplItemFn,
  block: &syn::ItemImpl,
) -> std::option::Option<crate::hand_generic_spelling::HandGenericSpelling> {
  let parameters: std::vec::Vec<std::string::String> = block
    .generics
    .type_params()
    .map(|parameter| parameter.ident.to_string())
    .collect();
  let syn::Expr::MethodCall(call) = crate::syn_trailing_expr::syn_trailing_expr(spelling)? else {
    return std::option::Option::None;
  };
  let syn::Expr::Call(spelled) = tried(&call.receiver)? else {
    return std::option::Option::None;
  };
  let syn::Expr::Path(path) = spelled.func.as_ref() else {
    return std::option::Option::None;
  };
  let parameter = crate::syn_hand_type::syn_hand_type(&path.qself.as_ref()?.ty)?.name;
  let [syn::Expr::Closure(closure)] = call.args.iter().collect::<std::vec::Vec<_>>()[..] else {
    return std::option::Option::None;
  };
  let [syn::Pat::Ident(value)] = closure.inputs.iter().collect::<std::vec::Vec<_>>()[..] else {
    return std::option::Option::None;
  };
  let syn::Expr::Block(body) = closure.body.as_ref() else {
    return std::option::Option::None;
  };
  let class = body
    .block
    .stmts
    .iter()
    .find_map(|statement| match statement {
      syn::Stmt::Local(local) => crate::syn_string_literal::syn_string_literal(argument(
        tried(&local.init.as_ref()?.expr)?,
        "new",
      )?),
      _ => std::option::Option::None,
    })?;
  let std::option::Option::Some(syn::Stmt::Expr(trailing, std::option::Option::None)) =
    body.block.stmts.last()
  else {
    return std::option::Option::None;
  };
  let syn::Expr::Call(applied) = tried(argument(argument(trailing, "Ok")?, "Generic")?)? else {
    return std::option::Option::None;
  };
  let syn::Expr::Macro(listed) = applied.args.iter().nth(1)? else {
    return std::option::Option::None;
  };
  let elements = listed
    .mac
    .parse_body_with(syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated)
    .ok()?;
  let arguments = elements
    .iter()
    .map(|element| generic_argument(element, &value.ident, &parameter))
    .collect::<std::option::Option<std::vec::Vec<_>>>()?;
  if !parameters.contains(&parameter) {
    return std::option::Option::None;
  }
  std::option::Option::Some(crate::hand_generic_spelling::HandGenericSpelling {
    class,
    arguments,
    parameters,
    meets: met(block),
  })
}

/// The lib constraints each type parameter of `block` meets by its bounds, by `ES_BOUND_TRAITS` (`impl<T: WeakKey>`
/// gives `T` the constraint `WeakKey`); a parameter bounded by no trait of the table has no entry.
fn met(
  block: &syn::ItemImpl,
) -> std::collections::BTreeMap<std::string::String, std::vec::Vec<std::string::String>> {
  block
    .generics
    .type_params()
    .filter_map(|parameter| {
      let met: std::vec::Vec<std::string::String> = parameter
        .bounds
        .iter()
        .filter_map(|bound| match bound {
          syn::TypeParamBound::Trait(bound) => bound.path.segments.last(),
          _ => std::option::Option::None,
        })
        .filter_map(|segment| {
          crate::es_bound_traits::ES_BOUND_TRAITS
            .iter()
            .find(|(rust, _)| segment.ident == rust)
            .map(|(_, lib)| std::string::String::from(*lib))
        })
        .collect();
      (!met.is_empty()).then(|| (parameter.ident.to_string(), met))
    })
    .collect()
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
        generic_spellings: std::collections::BTreeMap::new(),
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
          type_parameters: std::vec::Vec::new(),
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

  #[test]
  fn a_constructor_reads_each_alias_it_names_as_the_type_it_stands_for() {
    // Test: `Pair<T> = Fn1<T, TsVoid>`, declared in one file, and `Boxed = Promise<TsString>`, in another; a constructor
    // taking `&Ex<'s, Pair<TsString>>` and constructing `Ex<'s, Boxed>` reads as taking `Fn1<TsString, TsVoid>` and
    // constructing `Promise<TsString>`.
    // Justification: an alias names no lib type, so the ES agreement check compares what each alias stands for, from
    // any file, in a parameter and in the result alike.
    let constructor = "impl<'s, 'b, R: Ty, At: Place> crate::rust::block::Block<'s, 'b, R, At> {
      pub fn new_pair(&mut self, pair: &crate::rust::ex::Ex<'s, crate::rust::es::pair::Pair<crate::rust::ts_string::TsString>>) -> std::result::Result<crate::rust::ex::Ex<'s, Boxed>, E> {
        self.global_construct(\"Pair\", std::vec![pair.expr().clone()], pair.refs())
      }
    }";
    let surface = read(&[
      ("src/rust/es/new_pair.rs", constructor),
      (
        "src/rust/es/pair.rs",
        "pub type Pair<T> = crate::rust::fn1::Fn1<T, crate::rust::ts_void::TsVoid>;\npub type Boxed = crate::rust::promise::Promise<crate::rust::ts_string::TsString>;",
      ),
    ]);
    let hand = |name: &str, arguments: std::vec::Vec<crate::hand_type::HandType>| {
      crate::hand_type::HandType {
        name: std::string::String::from(name),
        arguments,
      }
    };
    let string = || hand("TsString", std::vec::Vec::new());
    std::assert_eq!(
      surface.map(|surface| surface.constructors),
      std::result::Result::Ok(std::vec![crate::hand_constructor::HandConstructor {
        rust_name: std::string::String::from("new_pair"),
        class: std::string::String::from("Pair"),
        parameters: std::vec![hand(
          "Fn1",
          std::vec![string(), hand("TsVoid", std::vec::Vec::new())]
        )],
        constructs: hand("Promise", std::vec![string()]),
        file: std::string::String::from("src/rust/es/new_pair.rs"),
        type_parameters: std::vec::Vec::new(),
      }])
    );
  }
  #[test]
  fn a_generic_spelling_is_read_as_its_class_and_arguments() {
    // Test: `TsMap<T>` spelling `Map` of `TsType::String` and its closure's value reads as the class `Map`, the arguments
    // `TsString` and `T`, and the parameter `T`; `TsType::Number` and `TsType::Boolean` read as `TsNumber` and
    // `TsBoolean`; a spelling with another element (`TsType::Undefined`), one mapping the spelling of a type that is not
    // its parameter (`<U as Ty>`), one naming its class by no string, one whose closure ends in another call, and one
    // taking two closure parameters each give no generic spelling.
    // Justification: the generic spelling is what `spelling of TsMap` checks; a misread class or argument would let a
    // marker spelled as another type pass as `instantiated`.
    let names = std::collections::BTreeMap::from([(
      std::string::String::from("TsMap"),
      std::string::String::from("Map"),
    )]);
    let read = |closure: &str, of: &str, elements: &str| {
      let source = std::format!(
        "impl<T: Ty> crate::rust::ty::Ty for TsMap<T> {{ fn spelling() -> R {{ <{of} as Ty>::spelling()?.try_map({closure} {{ let name = JsIdent::new(\"Map\")?; let name = TypeName::new(name)?; std::result::Result::Ok(TsType::Generic(GenericType::new(name, std::vec![{elements}])?)) }}) }} }}"
      );
      super::read_es_surface(
        &[(std::string::String::from("src/rust/ts_map.rs"), source)],
        &names,
      )
      .map(|surface| surface.generic_spellings.get("TsMap").cloned())
      .map_err(|error| error.to_string())
    };
    let spelled = |arguments: &[&str]| {
      std::result::Result::Ok(std::option::Option::Some(
        crate::hand_generic_spelling::HandGenericSpelling {
          class: std::string::String::from("Map"),
          arguments: arguments
            .iter()
            .map(|argument| crate::hand_type::HandType {
              name: std::string::String::from(*argument),
              arguments: std::vec::Vec::new(),
            })
            .collect(),
          parameters: std::vec![std::string::String::from("T")],
          meets: std::collections::BTreeMap::new(),
        },
      ))
    };
    std::assert_eq!(
      read(
        "|value|",
        "T",
        "crate::domain::ts_module::types::TsType::String, value"
      ),
      spelled(&["TsString", "T"])
    );
    std::assert_eq!(
      read("|value|", "T", "TsType::Number, TsType::Boolean"),
      spelled(&["TsNumber", "TsBoolean"])
    );
    for (closure, of, elements) in [
      ("|value|", "T", "TsType::Undefined, value"),
      ("|value|", "U", "TsType::String, value"),
      ("|value, other|", "T", "TsType::String, value"),
    ] {
      std::assert_eq!(
        read(closure, of, elements),
        std::result::Result::Ok(std::option::Option::None),
        "{elements}"
      );
    }
    for source in [
      "impl<T: Ty> Ty for TsMap<T> { fn spelling() -> R { <T as Ty>::spelling()?.try_map(|value| { let name = JsIdent::new(NAME)?; Ok(TsType::Generic(GenericType::new(name, vec![value])?)) }) } }",
      "impl<T: Ty> Ty for TsMap<T> { fn spelling() -> R { <T as Ty>::spelling()?.try_map(|value| { let name = JsIdent::new(\"Map\")?; other(name) }) } }",
    ] {
      std::assert_eq!(
        super::read_es_surface(
          &[(
            std::string::String::from("src/rust/ts_map.rs"),
            std::string::String::from(source)
          )],
          &names
        )
        .map(|surface| surface.generic_spellings),
        std::result::Result::Ok(std::collections::BTreeMap::new()),
        "{source}"
      );
    }
  }
  #[test]
  fn a_generic_spellings_type_parameters_meet_the_constraints_their_bounds_stand_for() {
    // Test: `WeakSet<T>` whose `T` is bounded by `crate::rust::weak_key::WeakKey`, alone or after `Ty`, reads `T` as
    // meeting the lib's `WeakKey`; bounded by `Ty` alone, by `WeakKeys`, or by a lifetime, `T` meets nothing and has no
    // entry.
    // Justification: a parameter's met constraints are what lets a generic spelling stand where the lib's type
    // parameter is constrained; a bound read as meeting a constraint it does not stand for would pass a weak set of
    // strings.
    let names = std::collections::BTreeMap::from([(
      std::string::String::from("WeakSet"),
      std::string::String::from("WeakSet"),
    )]);
    let met = |bounds: &str| {
      let source = std::format!(
        "impl<T: {bounds}> crate::rust::ty::Ty for WeakSet<T> {{ fn spelling() -> R {{ <T as Ty>::spelling()?.try_map(|value| {{ let name = JsIdent::new(\"WeakSet\")?; let name = TypeName::new(name)?; std::result::Result::Ok(TsType::Generic(GenericType::new(name, std::vec![value])?)) }}) }} }}"
      );
      super::read_es_surface(
        &[(std::string::String::from("src/rust/es/weak_set.rs"), source)],
        &names,
      )
      .map(|surface| {
        surface
          .generic_spellings
          .get("WeakSet")
          .map(|generic| generic.meets.clone())
      })
      .map_err(|error| error.to_string())
    };
    let meets = |constraints: &[&str]| {
      std::result::Result::Ok(std::option::Option::Some(
        constraints
          .iter()
          .map(|constraint| {
            (
              std::string::String::from("T"),
              std::vec![std::string::String::from(*constraint)],
            )
          })
          .collect::<std::collections::BTreeMap<_, _>>(),
      ))
    };
    std::assert_eq!(met("crate::rust::weak_key::WeakKey"), meets(&["WeakKey"]));
    std::assert_eq!(met("Ty + WeakKey"), meets(&["WeakKey"]));
    for bounds in ["Ty", "WeakKeys", "'static"] {
      std::assert_eq!(met(bounds), meets(&[]), "{bounds}");
    }
  }
}
