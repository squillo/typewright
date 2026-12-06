//! Test: a downstream crate cannot grant the DOM to a place that lacks it.
//! Justification: `Has<Dom>` for `InServiceWorker` would let a service worker's script read `document`; both
//! the trait and the place are this crate's, so the orphan rule refuses the grant anywhere else (TW-10 E3).

impl typewright::rust::has::Has<typewright::rust::dom::Dom>
  for typewright::rust::in_service_worker::InServiceWorker
{
}

fn main() {}

// Revision History
// - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): NEW.
