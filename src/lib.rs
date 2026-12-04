//! **Deprecated: this crate is now [`weirdnet-streaming`](https://crates.io/crates/weirdnet-streaming).**
//!
//! Version 0.3.2 only re-exports `weirdnet-streaming`, whole, so everything built on `weirdnet-audio-stream` keeps compiling and
//! shares its types with code that uses the new crate. The API is the 0.3 API unchanged (publisher, hub, recorded sources, `net`,
//! `clock`, and `remote` under feature `route`), plus what `weirdnet-streaming` adds (`transport`, `stage`, `align`, `bus`,
//! `listen`, `along`, `clocked`).
//!
//! To move over, depend on `weirdnet-streaming` and write `weirdnet_streaming` where you wrote `weirdnet_audio_stream`.
//! No further releases are planned here beyond keeping the re-export in step.
#![forbid(unsafe_code)]

#[doc(inline)]
pub use weirdnet_streaming::*;
