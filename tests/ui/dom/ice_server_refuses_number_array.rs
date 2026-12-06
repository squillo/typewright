//! Test: an ICE server refuses both an array of numbers and a readonly array of strings as its URLs.
//! Justification: the required urls member admits a string or an array of strings.
//!
//! Revision History
//! - 2026-11-28T22:15:57Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): NEW.

type Server = typewright::rust::dom::webrtc::rtc_ice_server::RtcIceServer;

fn wrong<'s>(
  numbers: &typewright::rust::ex::Ex<'s, typewright::rust::ts_array::TsArray<typewright::rust::ts_number::TsNumber>>,
  readonly: &typewright::rust::ex::Ex<'s, typewright::rust::ts_readonly_array::TsReadonlyArray<typewright::rust::ts_string::TsString>>,
) {
  let _ = Server::new(numbers);
  let _ = Server::new(readonly);
}

fn main() {}
