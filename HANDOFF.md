# Handoff

Running log for [weirdnet-audio-stream](https://github.com/WeirdBrains/weirdnet-audio-stream), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-02 - Released 0.1.0

Tag v0.1.0, release commit 2ef2681, published on crates.io after green CI on f9af83f.

## 2026-12-02 - First version

**What changed:** the whole crate: `StreamInfo`, `Frame` (raw PCM helpers), `Publisher` and `Listener` with bounded queues and overflow policies, `MemorySource` and `Recording`, `Stats`, the `wire` format, and `net` (`Hub`, `serve`, `Subscriber`, `StreamAuth`) on weirdnet-net streams.

**Checks:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: 13 in-process tests (fan-out, each overflow policy, late join at a key frame, info changes and the end, recorded seeking, wire round trips and malformed messages, statistics) and 3 network tests on two to four real nodes over loopback TCP (two subscribers get every frame, a stranger is refused, an unknown stream is refused, a subscriber that never reads does not stall another, a recorded stream plays from a position). `cargo run --example tone`.

**Not tested:** a relayed path; measured delay and jitter between two machines (the plan asks for these numbers in P6c); content-store recordings (recordings are in memory).

**What's left:** recordings in the weirdnet-net content store with byte-range seeking; the periodic sender report and time probe planned for monitor capture; an adapter for weirdnet-service's `Authorize`.

**Next:** the drum machine's listen-along (P6c) publishes its master out through this crate; the collab app's talkback uses it with a voice stream class in the stream metadata.
