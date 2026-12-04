# Changelog

## [Unreleased]

## [0.3.2] - 2026-12-04

- Deprecated. This crate is now `weirdnet-streaming`; 0.3.2 re-exports it whole, a patch because the API is only added to, so every `^0.3` dependent picks it up (the 0.3 API unchanged, `route` forwarded) so existing dependents keep compiling. The code, tests and example moved there.

## [0.3.1] - 2026-12-03

- Fixed: the sender's `epoch_ns` was one block early (it counted the block just read as already past), so capture times were early by the sender's block length; senders with different block sizes did not line up exactly.

## [0.3.0] - 2026-12-03

- `RemoteOptions::align_ms`: every received link aims at one whole delay (its buffer is that minus its transit, at least `MIN_BUFFER_MS`), so audio made at the same moment on different nodes arrives together; links more than 10 ms off their target are corrected at once by dropping or adding silence. `LinkReport` gains `target_frames`, `aligned` and `sender_epoch_ns`.

- `RemoteOptions::send_hold_ms`: holds sent frames to simulate a longer path (tests and demonstrations).

## [0.2.0] - 2026-12-03

- `clock`: `serve_clock` and `measure` on `/weirdnet/audio-clock/1` (the offset of another node's clock from the exchange with the shortest round trip), and `DriftFit` (offset at any moment and drift in ppm by least squares).

- `remote` (feature `route`): `RemoteExecutor`, a weirdnet-audio-route executor between a weirdnet-audio-engine 0.5 router and other nodes: sends through a router tap and a raw PCM stream (id = port id, `epoch_ns` parameter), receives through a subscription, the weirdnet-dsp 0.3 resampler, a playout level with a drift-following trim, and a router input; `LinkReport` per link (state with `Denied`, transit, buffer, delay, clock offset and drift, trim, loss).

## [0.1.0] - 2026-12-02

First release: publisher with per-listener queues and overflow policies, recorded sources with seeking, arrival statistics, and streams over weirdnet-net with per-subscription authorisation.
