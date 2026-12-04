# weirdnet-audio-stream agents

The collective `AGENTS.md` in `WeirdBrains/agent-rules` is mandatory and wins on conflict.
- This crate is a deprecation shim: it re-exports `weirdnet-streaming` and nothing else. Do not add code here; make changes in `weirdnet-streaming`.
- Keep the `route` feature forwarded to `weirdnet-streaming/route`.
- Public repo: the public-content rules apply (no host names, home paths or IPs; the owner is m3talsmith; clickable links).
- Build outside the source checkout, with `CARGO_TARGET_DIR` on a scratch disk; clean targets afterwards.
