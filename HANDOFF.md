# Handoff

Running log for [weirdnet-audio-stream](https://github.com/WeirdBrains/weirdnet-audio-stream), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-03 - Clock and remote routing (S2)

**What changed:** `clock` (offset by request and reply on `/weirdnet/audio-clock/1`, min round trip; `DriftFit`), and `remote` behind feature `route`: `RemoteExecutor` carries graph connections between a weirdnet-audio-engine router and other nodes (tap and publisher to send; subscriber, resampler, playout level with a PI trim on the buffer level, and router input to receive), with a `LinkReport` per link. The subscription is gated by the hub's `StreamAuth`, so permissions refused by the sender show as `Denied`.

**Checks:** `cargo fmt --check`, `cargo clippy --all-targets --features route -- -D warnings`, `cargo test --features route`. tests/remote.rs runs three real nodes over loopback TCP, each with a router rendered in real time on its own thread: a 48 kHz sender whose device runs 200 ppm fast and whose clock is 3 s ahead, and two 44.1 kHz receivers, one refused. Measured on an idle machine after 8 s: transit 1.8 to 2.2 ms, whole delay 1875 to 1927 frames (42.5 to 43.7 ms, with 40 ms of playout), clock offset within 13 µs of 3 s, clock drift 0.1 to 2.4 ppm (the clocks are really the same), trim 120 to 170 ppm and still converging on 200; the received tone is 440 Hz at its sent level; the refused receiver is `Denied` and hears silence. About 2600 frames are missing at the start, before the playout buffer fills.

**Not tested:** two physical machines; a relayed path; real device clocks.

**What's left:** a collab or songnotes `StreamAuth` that checks `route.connect` against project roles (app side); a faster-settling trim; carrying the measured delay into `Graph::set_measured_delay` (the app does this from the reports).

## 2026-12-02 - Released 0.1.0

Tag v0.1.0, release commit 2ef2681, published on crates.io after green CI on f9af83f.

## 2026-12-02 - First version

**What changed:** the whole crate: `StreamInfo`, `Frame` (raw PCM helpers), `Publisher` and `Listener` with bounded queues and overflow policies, `MemorySource` and `Recording`, `Stats`, the `wire` format, and `net` (`Hub`, `serve`, `Subscriber`, `StreamAuth`) on weirdnet-net streams.

**Checks:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: 13 in-process tests (fan-out, each overflow policy, late join at a key frame, info changes and the end, recorded seeking, wire round trips and malformed messages, statistics) and 3 network tests on two to four real nodes over loopback TCP (two subscribers get every frame, a stranger is refused, an unknown stream is refused, a subscriber that never reads does not stall another, a recorded stream plays from a position). `cargo run --example tone`.

**Not tested:** a relayed path; measured delay and jitter between two machines (the plan asks for these numbers in P6c); content-store recordings (recordings are in memory).

**What's left:** recordings in the weirdnet-net content store with byte-range seeking; the periodic sender report and time probe planned for monitor capture; an adapter for weirdnet-service's `Authorize`.

**Next:** the drum machine's listen-along (P6c) publishes its master out through this crate; the collab app's talkback uses it with a voice stream class in the stream metadata.
