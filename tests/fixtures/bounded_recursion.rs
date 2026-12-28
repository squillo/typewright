//! Bounded self-recursion through forward handles (G22, the owner's ruling "Bounded recursion": no loop is added to the
//! model), shared by the byte pins, the corpus and the Boa vector.
//!
//! Three functions, each calling itself through its own forward handle, each with its bound in its parameter:
//! - `climb(depth)`, a counted walk: it moves a state record's cursor to the cursor's parent node, adds one hop and
//!   calls itself with the depth one lower, stopping at depth 0 or at a `null` parent;
//! - `flood(head)`, a queue walk over an array that grows by one element at every visit: it stops at the hard cap
//!   `head === 4`, which it reaches, since the array never ends;
//! - `scan(head)`, the same walk over an array that does not grow, which stops at the end of the array first.
//!
//! Revision History
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): NEW.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): each function built through `Block::forward`, its closure returning the body the gap built; the same program, byte for byte.
//! - 2026-12-22T04:15:44Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the cursor's `ParentNode | null` field is given `into()` of its value, a `NullableInit`, which a state record's `P | null` field holds now so that it can also take a bare `null`; the program builds the same bytes.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

typewright::state_record! {
  /// Where the counted walk is, and how many hops it made.
  pub struct Cursor {
    pub node: typewright::rust::nullable::Nullable<typewright::rust::dom::core::parent_node::ParentNode>,
    pub hops: typewright::rust::ts_number::TsNumber,
  }
}

pub fn program() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Number = typewright::rust::ts_number::TsNumber;
  type Step = typewright::rust::fn1::Fn1<Number, typewright::rust::ts_void::TsVoid>;
  type Parent = typewright::rust::dom::core::parent_node::ParentNode;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let leaf = b.constant("leaf", &document.get_element_by_id(&b.string("leaf"))?)?;
      let leaf = b.guard_not_null(&leaf)?;
      let upper = b.constant("upper", &document.get_element_by_id(&b.string("top"))?)?;
      let upper = b.guard_not_null(&upper)?;
      let cursor = b.state::<Cursor>(
        "cursor",
        Cursor {
          node: leaf.widen::<Parent>().or_null().into(),
          hops: b.number(0.0),
        },
      )?;
      let queue = b.constant("queue", &b.array(&b.string("a"), &[])?)?;
      let visited = b.constant("visited", &b.array(&b.string("start"), &[])?)?;
      let fixed = b.constant("fixed", &b.array(&b.string("x"), &[&b.string("y")])?)?;
      let climb = b.forward::<Step, _>("climb", |gap, climb| {
        gap.void_arrow1::<Number, _>("depth", |b, depth| {
          b.if_(&depth.strict_eq(&b.number(0.0)), |b| b.bail())?;
          let fields = cursor.places()?;
          let node = b.constant("node", &fields.node.get())?;
          let node = b.guard_not_null(&node)?;
          let parent = typewright::rust::dom::core::node::NodeMembers::parent_node(&*node)?;
          b.set_field(&fields.node, &parent)?;
          b.set_field(&fields.hops, &fields.hops.get().plus_number(&b.number(1.0)))?;
          b.run(&climb.call1(&depth.plus_number(&b.number(-1.0))))
        })
      })?;
      let flood = b.forward::<Step, _>("flood", |gap, flood| {
        gap.void_arrow1::<Number, _>("head", |b, head| {
          b.if_(&head.strict_eq(&b.number(4.0)), |b| b.bail())?;
          let item = b.constant("item", &queue.index(head))?;
          let item = b.guard_defined(&item)?;
          b.run(&queue.push(&item.concat(&b.string(">")))?)?;
          b.run(&flood.call1(&head.plus_number(&b.number(1.0))))
        })
      })?;
      let scan = b.forward::<Step, _>("scan", |gap, scan| {
        gap.void_arrow1::<Number, _>("head", |b, head| {
          b.if_(&head.strict_eq(&b.number(4.0)), |b| b.bail())?;
          let item = b.constant("item", &fixed.index(head))?;
          let item = b.guard_defined(&item)?;
          b.run(&visited.push(&item)?)?;
          b.run(&scan.call1(&head.plus_number(&b.number(1.0))))
        })
      })?;
      let fields = cursor.places()?;
      b.run(&climb.call1(&b.number(5.0)))?;
      b.constant("deep", &fields.hops.get())?;
      b.set_field(&fields.node, &upper.widen::<Parent>().or_null())?;
      b.set_field(&fields.hops, &b.number(0.0))?;
      b.run(&climb.call1(&b.number(5.0)))?;
      b.constant("shallow", &fields.hops.get())?;
      b.run(&flood.call1(&b.number(0.0)))?;
      b.run(&scan.call1(&b.number(0.0)))?;
      Ok(())
    },
  )
}
