# Hisense

Hisense (VIDAA) TVs, over the MQTT broker built into the set — the same one its own Remote NOW
app talks to, on port 36669.

One box, two things it does — same split as Roku: "watch Netflix" is the `media_player`, volume
and input are the `tv`. There is no player-only variant to ship separately; every Hisense set
speaking this protocol has a screen.

## Setup

No discovery beyond matching a known Hisense MAC prefix on an existing scan — the broker gives
away nothing before it is spoken to, so there is no probe that identifies one honestly. Setup
asks for the TV's address and MAC address; both are on the TV under Settings → Network → check
the network status, or the label on the back of the set.

The MAC is not cosmetic: the broker is not running while the TV is off or asleep, so `on` is a
Wake-on-LAN packet rather than a keypress, and Wake-on-LAN has nothing to aim at without it.

### The on-screen PIN

Some models pair a new remote with a 4-digit code shown on screen the first time it hears from
one. Nothing to press first — it appears on its own once this driver's first command reaches the
TV — and it is entered through the `pair` action on the device, not through setup. Until it is
entered, commands reach the TV and are ignored.

## Over IR: `hisense.tv.ir`

For a set from before VIDAA, which has no broker for `hisense.tv` to reach. Pick the IR
variant when adding the television and bind an emitter to its IR connection.

| | `hisense.tv` | `hisense.tv.ir` |
|---|---|---|
| how | MQTT, over the network | IR emitter |
| runtime | wasm | `commands.toml`, no code |
| power | on / off | toggle only — a room cannot power it |
| input | discrete | Input key only — a room cannot pick one |
| volume | set, up/down, mute | up/down, mute — a held key is repeated presses |
| apps | listed and launched | d-pad, transport, Home |
| state | reported | none |

Codes: Flipper-IRDB (CC0) at `677dcea60a8b`, the 65K3300UW and K321UW files, which agree. Check
power, volume and the d-pad on the real set before relying on it, and try to learn a discrete
power-on: until there is one, "watch" in a room cannot turn this set on.

Over IR nothing comes back, so this driver reports no state — not power, not input, not what
is playing — rather than guess one that goes stale the first time somebody picks up the real
remote. That decides what is mapped: core's pathfinder sends `on` and `set_input` on every
route unless the device has *reported* already being there, so those are mapped only to
discrete codes, never to a toggle. `cargo test --test ir` drives every command into a fake
emitter with driver-sdk's `ir::Rig`; `junodrv check` runs the same check at pack time.

No `hold`: a driver cannot see whether its emitter can keep a key down, and an openHC
controller's cannot, so a held button is repeated presses.

Codes are written in protocol form (`NEC1 D S F`) and rendered to Pronto by `junodrv pack`. A
key the table lacks can be learned from the real remote — capture it (a Flipper Zero is the
simplest) and `junodrv ir <capture.ir>` prints the line to add.

## Building

```bash
cargo build --release
```

Releases are built by [`junohouse/driver-ci`](https://github.com/junohouse/driver-ci): push to
`main` for a beta, tag `v1.2.0` for a release. To work on this against a local core checkout,
uncomment the `[patch]` block in `Cargo.toml`.
