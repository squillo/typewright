//! An interface declaration printed alone, as a script-scope ambient declaration: `interface Name { … }` with no
//! `export`.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Like `fragment_printer`, this leaf is the PUBLIC
//! entry of its part: a consumer that writes a TypeScript declaration file by hand prints an `InterfaceDecl` here
//! and places the text itself. The body is `interface_printer::print_interface`'s, the same one an exported
//! interface (`module_item::ModuleItem::ExportInterface`) prints after `export `; this door adds no `export`, so a
//! `.d.ts` holding the text stays a script, and an interface of a name that is already declared there merges with
//! it (TypeScript's declaration merging). An interface needs no `declare`: it is a type only.
//!
//! SHAPE. `interface Name {`, one member per line one level in, then `}`; `interface Name {}` when it has none.
//! NOTHING follows the closing brace: the caller owns the line break after it, as for a fragment. The style decides
//! the indent and the quote of a string literal type (`PrintStyle`).
//!
//! Revision History
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): NEW leaf, one public function
//!   (`print_ambient_interface`, G26).

/// Prints `declared` in `style` as a script-scope declaration, `interface Name { … }` with no `export` and no line
/// break after the closing brace (the module documentation).
///
/// ```
/// let ident = |text: &str| typewright::domain::js_literal::js_ident::JsIdent::new(text).unwrap();
/// let declared = typewright::domain::ts_module::interface_decl::InterfaceDecl::new(
///   typewright::domain::ts_module::type_name::TypeName::new(ident("Point")).unwrap(),
///   std::vec![
///     typewright::domain::ts_module::type_member::TypeMember::required(
///       typewright::domain::ts_module::member_name::MemberName::new("x").unwrap(),
///       typewright::domain::ts_module::types::TsType::Number,
///     ),
///     typewright::domain::ts_module::type_member::TypeMember::optional(
///       typewright::domain::ts_module::member_name::MemberName::new("label").unwrap(),
///       typewright::domain::ts_module::types::TsType::String,
///     ),
///   ],
/// )
/// .unwrap();
/// std::assert_eq!(
///   typewright::domain::ts_module::ambient_interface_printer::print_ambient_interface(
///     &declared,
///     typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
///   ),
///   "interface Point {\n  x: number;\n  label?: string;\n}"
/// );
/// ```
pub fn print_ambient_interface<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  declared: &crate::domain::ts_module::interface_decl::InterfaceDecl<V>,
  style: crate::domain::ts_module::print_style::PrintStyle,
) -> std::string::String {
  let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(style);
  crate::domain::ts_module::interface_printer::print_interface(&mut writer, declared);
  writer.finish()
}
