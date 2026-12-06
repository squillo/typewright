//! An ambient value supplied by a consumer in the environments it names.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Fill the ambient declaration placeholder with a checked foreign contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A checked global name, its TypeScript type and the environments providing the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignDecl {
  name: crate::domain::js_literal::js_ident::JsIdent,
  ty: crate::domain::ts_module::types::TsType,
  environments:
    std::collections::BTreeSet<crate::domain::environment::target_environment::Environment>,
}

impl ForeignDecl {
  /// Checks the name against the language and the pinned browser and worker libraries.
  pub fn new(
    name: &str,
    ty: crate::domain::ts_module::types::TsType,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    let ident = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    crate::domain::ts_module::type_name::TypeName::new(ident.clone())?;
    const LANGUAGE_AND_HOST: &[&str] = &[
      "AggregateError",
      "ArrayBuffer",
      "Atomics",
      "BigInt",
      "BigInt64Array",
      "BigUint64Array",
      "Boolean",
      "DataView",
      "Date",
      "DisposableStack",
      "AsyncDisposableStack",
      "Error",
      "EvalError",
      "FinalizationRegistry",
      "Float16Array",
      "Float32Array",
      "Float64Array",
      "Function",
      "Int8Array",
      "Int16Array",
      "Int32Array",
      "Intl",
      "Iterator",
      "JSON",
      "Map",
      "Math",
      "Number",
      "Object",
      "Proxy",
      "RangeError",
      "ReferenceError",
      "Reflect",
      "RegExp",
      "Set",
      "SharedArrayBuffer",
      "String",
      "SuppressedError",
      "Symbol",
      "SyntaxError",
      "Temporal",
      "TypeError",
      "URIError",
      "Uint8Array",
      "Uint8ClampedArray",
      "Uint16Array",
      "Uint32Array",
      "WeakMap",
      "WeakRef",
      "WeakSet",
      "WebAssembly",
      "decodeURI",
      "decodeURIComponent",
      "encodeURI",
      "encodeURIComponent",
      "escape",
      "eval",
      "globalThis",
      "isFinite",
      "isNaN",
      "parseFloat",
      "parseInt",
      "unescape",
      "arguments",
      "constructor",
      "__proto__",
      "toString",
      "valueOf",
      "hasOwnProperty",
      "isPrototypeOf",
      "propertyIsEnumerable",
      "toLocaleString",
      "__defineGetter__",
      "__defineSetter__",
      "__lookupGetter__",
      "__lookupSetter__",
      "trustedTypes",
      "publish",
      crate::domain::ts_module::host_member::CHROME,
      crate::domain::ts_module::host_member::BROWSER,
    ];
    if LANGUAGE_AND_HOST.contains(&name)
      || include_str!("../../rust/dom/web_globals.txt")
        .lines()
        .any(|global| global == name)
    {
      return Err(crate::error::build_error::BuildError::Redeclared {
        ident: name.to_owned(),
      });
    }
    Ok(Self {
      name: ident,
      ty,
      environments: environments.iter().copied().collect(),
    })
  }

  /// The bare name the host supplies.
  pub fn name(&self) -> &crate::domain::js_literal::js_ident::JsIdent {
    &self.name
  }

  /// The type printed in the ambient declaration.
  pub fn ty(&self) -> &crate::domain::ts_module::types::TsType {
    &self.ty
  }

  /// Whether the host supplies this value in the given environment.
  pub fn available_in(
    &self,
    environment: crate::domain::environment::target_environment::Environment,
  ) -> bool {
    self.environments.contains(&environment)
  }

  /// Keeps one declaration per spelling. Repeated identical reads share it.
  pub(crate) fn register(
    &self,
    declarations: &mut std::vec::Vec<Self>,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    match declarations.iter().find(|decl| decl.name == self.name) {
      Some(decl) if decl != self => Err(crate::error::build_error::BuildError::Redeclared {
        ident: self.name.as_str().to_owned(),
      }),
      Some(_) => Ok(()),
      None => {
        declarations.push(self.clone());
        Ok(())
      }
    }
  }
}
