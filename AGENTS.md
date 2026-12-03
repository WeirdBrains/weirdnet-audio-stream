# weirdnet-audio-stream agents

The collective `AGENTS.md` in `WeirdBrains/agent-rules` is mandatory and wins on conflict.
- App-agnostic: no SongNotes (or other app) types or names. The crate never reads codec payloads or app metadata.
- The publisher never blocks: a slow listener follows its own overflow policy.
- Public repo: the public-content rules apply (no host names, home paths or IPs; the owner is m3talsmith; clickable links).
- Build outside the source checkout, with `CARGO_TARGET_DIR` on a scratch disk; clean targets afterwards.
