//! `hisense.tv.ir` pressed into a fake `ir_out` port. See `commands.toml`.

use driver_sdk::ir::{Rig, to_pronto};
use serde_json::json;

fn rig() -> Rig {
    Rig::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), "hisense.tv.ir").unwrap()
}

fn code(form: &str) -> Option<String> {
    Some(to_pronto(form).unwrap())
}

#[test]
fn passes_the_pack_check() {
    let r = rig().check();
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
    assert!(r.notes.is_empty(), "every key the contract offers has a code: {:#?}", r.notes);
}

/// The pathfinder sends `on` and `set_input` on every route, because an IR set never reports
/// that it is already on. Only a toggle exists for either, so neither may be mapped.
#[test]
fn route_commands_are_never_a_toggle() {
    let tv = rig();
    for (cmd, args) in [("on", json!({})), ("off", json!({})), ("set_input", json!({ "connection": 1 }))] {
        let err = tv.press("tv", cmd, args).unwrap_err();
        assert!(err.contains("no mapping"), "{cmd}: {err}");
    }
    assert_eq!(tv.press("tv", "power_toggle", json!({})).unwrap().code, code("NEC1 0 191 13"));
}

#[test]
fn both_proxies_reach_the_port() {
    let tv = rig();
    assert_eq!(tv.press("tv", "volume_down", json!({})).unwrap().code, code("NEC1 0 191 67"));
    assert_eq!(tv.press("media_player", "scan_forward", json!({})).unwrap().code, code("NEC1 0 191 89"));
    assert_eq!(tv.press("media_player", "dpad", json!({ "key": "select" })).unwrap().code, code("NEC1 0 191 21"));
}

/// The house's emitter is an openHC controller, whose ports cannot hold a key. Everything this
/// driver offers has to work there too.
#[test]
fn works_on_a_port_that_cannot_hold() {
    let r = rig().on_port(json!({ "supports_repeat": false })).check();
    assert!(r.errors.is_empty(), "{:#?}", r.errors);
}
