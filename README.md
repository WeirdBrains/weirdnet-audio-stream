# weirdnet-audio-stream (deprecated)

[![crates.io](https://img.shields.io/crates/v/weirdnet-audio-stream.svg)](https://crates.io/crates/weirdnet-audio-stream)
[![docs.rs](https://docs.rs/weirdnet-audio-stream/badge.svg)](https://docs.rs/weirdnet-audio-stream)

**This crate is now [weirdnet-streaming](https://crates.io/crates/weirdnet-streaming).** Version 0.3.2 re-exports it whole, so code that depends on `weirdnet-audio-stream` 0.3 keeps compiling (cargo picks 0.3.2 by itself) and shares its types with code that uses the new crate. The 0.3 API (publisher and hub, recorded sources, `net`, `clock`, and `remote` under feature `route`) is unchanged; the new crate adds the follow-transport protocol and the loop-positioned streams for record-along.

Part of [Weirdnet](https://net.weirdbrains.com) by [Weird Brains](https://weirdbrains.com). BSD-3-Clause.

## Moving over

In `Cargo.toml`, replace

```toml
weirdnet-audio-stream = { version = "0.3", features = ["route"] }
```

with

```toml
weirdnet-streaming = { version = "0.1", features = ["route"] }
```

and write `weirdnet_streaming` where you wrote `weirdnet_audio_stream`. Nothing else changes. The source is in [weirdnet-streaming](https://github.com/WeirdBrains/weirdnet-streaming); this repository only keeps the re-export.
