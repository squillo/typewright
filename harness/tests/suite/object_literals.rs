//! Own properties of fresh objects and class initialization, executed in Boa.
//!
//! Revision History
//! - 2026-11-28T21:07:28Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): NEW own-property and static initialization vectors.
//! - 2026-11-29T00:09:27Z @AI(typewright-v1 TW-11 take-in, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): the L8 pattern leaves convert their checked identifier `.into()` a `Name`, the binding type of pattern leaves and rests since the Unicode binding landing.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

#[test]
fn computed_keys_and_spread_define_own_data_properties()
-> std::result::Result<(), crate::common::Failure> {
  // Test: define __proto__ from a key binding, then spread the object after giving it an enumerable inherited
  // property and a hidden own property. Read back prototypes, descriptors, payload identity and overwrite order.
  // Justification: prototype writes and inherited or non-enumerable copies would each change a separate observation.
  type Expr = crate::common::Expr;
  type Property = typewright::domain::ts_module::object_property::ObjectProperty;
  let name = crate::common::name;
  let text = crate::common::text;
  let bind = crate::common::bind;
  let object_call = |method, args| crate::common::call(name("Object")?, method, args);
  let own = |object, key| object_call("hasOwn", std::vec![object, text(key)]);
  let prototype_ok = |object| -> std::result::Result<Expr, crate::common::Failure> {
    Ok(crate::common::same(
      object_call("getPrototypeOf", std::vec![object])?,
      crate::common::dot(name("Object")?, "prototype")?,
    ))
  };
  let body = std::vec![
    bind("key", text("__proto__"))?,
    bind("payload", Expr::object(std::vec![])?)?,
    bind(
      "source",
      Expr::Object(std::vec![
        Property::Computed {
          key: name("key")?,
          value: name("payload")?
        },
        Property::named("count", Expr::number(1.0), 1)?,
      ])
    )?,
    crate::common::keep("originalPrototype", prototype_ok(name("source")?)?)?,
    crate::common::run(object_call(
      "setPrototypeOf",
      std::vec![
        name("source")?,
        Expr::object(std::vec![("inherited", Expr::boolean(true))])?
      ]
    )?),
    crate::common::run(object_call(
      "defineProperty",
      std::vec![
        name("source")?,
        text("hidden"),
        Expr::object(std::vec![("value", Expr::boolean(true))])?
      ]
    )?),
    bind(
      "copy",
      Expr::Object(std::vec![
        Property::Spread(name("source")?),
        Property::named("count", Expr::number(2.0), 1)?
      ])
    )?,
    bind(
      "descriptor",
      object_call(
        "getOwnPropertyDescriptor",
        std::vec![name("copy")?, name("key")?]
      )?
    )?,
    crate::common::keep(
      "observed",
      Expr::array(std::vec![
        own(name("source")?, "__proto__")?,
        own(name("copy")?, "__proto__")?,
        prototype_ok(name("copy")?)?,
        crate::common::same(
          crate::common::dot(name("descriptor")?, "value")?,
          name("payload")?
        ),
        crate::common::dot(name("descriptor")?, "enumerable")?,
        crate::common::dot(name("descriptor")?, "writable")?,
        crate::common::dot(name("descriptor")?, "configurable")?,
        own(name("copy")?, "inherited")?,
        own(name("copy")?, "hidden")?,
        crate::common::dot(name("source")?, "count")?,
        crate::common::dot(name("copy")?, "count")?,
      ])
    )?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["originalPrototype", "observed"])?,
    std::vec![
      serde_json::json!(true),
      serde_json::json!([true, true, true, true, true, true, true, false, false, 1, 2])
    ]
  );
  Ok(())
}

#[test]
fn static_blocks_run_once_at_definition_in_order() -> std::result::Result<(), crate::common::Failure>
{
  // Test: two static blocks append a static field and a letter before either instance is constructed.
  // Justification: a block emitted as instance initialization or in reverse order changes the log.
  let class = typewright::domain::ts_module::class_decl::ClassDecl::new(
    crate::common::ident("C")?,
    None,
    std::vec![typewright::domain::ts_module::class_field::ClassField {
      name: typewright::domain::ts_module::member_name::MemberName::new("prefix")?,
      is_static: true,
      ty: None,
      init: Some(crate::common::text("a")),
    }],
    None,
    std::vec![],
  )?
  .with_static_block(std::vec![crate::common::keep(
    "log",
    crate::common::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      crate::common::name("log")?,
      crate::common::dot(crate::common::Expr::This, "prefix")?,
    )
  )?])
  .with_static_block(std::vec![crate::common::log_label("b")?]);
  let make = || -> std::result::Result<crate::common::Stmt, crate::common::Failure> {
    Ok(crate::common::run(crate::common::Expr::construct(
      crate::common::name("C")?,
      std::vec![],
    )))
  };
  let body = std::vec![
    crate::common::keep("log", crate::common::text(""))?,
    crate::common::Stmt::Class(class),
    crate::common::keep("before", crate::common::name("log")?)?,
    make()?,
    make()?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["before", "log"])?,
    std::vec![serde_json::json!("ab"), serde_json::json!("ab")]
  );
  Ok(())
}

#[test]
fn nested_rest_copies_the_remaining_inner_properties()
-> std::result::Result<(), crate::common::Failure> {
  // Test: the inner binding selects one property and binds the others under a fresh name.
  // Justification: collecting at the outer level or retaining the selected key produces a different object.
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  type Expr = crate::common::Expr;
  let property = |key, value| -> std::result::Result<_, crate::common::Failure> {
    Ok(
      typewright::domain::ts_module::pattern_property::PatternProperty {
        key: typewright::domain::ts_module::member_name::MemberName::new(key)?,
        value,
        default: None,
      },
    )
  };
  let inner = Pattern::Object {
    properties: std::vec![property(
      "count",
      Pattern::Name(crate::common::ident("count")?.into())
    )?],
    rest: Some(crate::common::ident("rest")?.into()),
  };
  let pattern =
    typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Object {
      properties: std::vec![property("a", inner)?],
      rest: None,
    })?;
  let body = std::vec![
    crate::common::Stmt::ConstPattern {
      pattern,
      annotation: None,
      init: Expr::object(std::vec![
        ("outer", Expr::boolean(true)),
        (
          "a",
          Expr::object(std::vec![
            ("count", Expr::number(1.0)),
            ("label", Expr::string("inner"))
          ])?
        ),
      ])?,
    },
    crate::common::keep("observed", crate::common::name("rest")?)?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["observed"])?,
    std::vec![serde_json::json!({"label":"inner"})]
  );
  Ok(())
}
