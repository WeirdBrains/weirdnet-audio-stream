# Changelog

## [Unreleased]

- `clock`: `serve_clock` and `measure` on `/weirdnet/audio-clock/1` (the offset of another node's clock from the exchange with the shortest round trip), and `DriftFit` (offset at any moment and drift in ppm by least squares).

## [0.1.0] - 2026-12-02

First release: publisher with per-listener queues and overflow policies, recorded sources with seeking, arrival statistics, and streams over weirdnet-net with per-subscription authorisation.
