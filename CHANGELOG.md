# Changelog

All notable changes to this project are documented here, in the format of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.3.0] - 2026-12-05

### Added

- Cluster: sign the calls to nodes with a cluster secret and encrypt them.

### Fixed

- export: serve the metrics at /metrics on the address --listen gives.
- collect: ask every node at the same time, so a slow node delays only its own reading.
- doctor: report a node without a cluster block as not-clustered and not as no-peer-view.
- collect: name the status a node refuses a request with.

## [0.2.0] - 2026-11-02

### Changed

- build: update egui to 0.37 and require Rust 1.95 or later.
- Window: redraw it flat with a violet accent, cards for nodes and a side panel for findings.

## [0.1.0] - 2026-10-24

### Added

- Model: ClusterSnapshot and wire types keep the server's distinctions: unknown is not zero, absent is not empty.
- Doctor: eight consistency rules as pure functions, each with a test and a negative control.
- Metrics: an OpenMetrics encoder for what only an observer measures, every rule held at zero when idle.
- Binaries: lokpit and lokpit-gui, sharing one core.
- Collect: staged polling of health, cluster state, peers, devices and loaded models, one endpoint at a time.
- CLI: watch, doctor and export, running against real nodes.
- Watch: a ratatui view naming each node by its id, with its devices, resident models and in-flight requests.
- Discovery: passive multicast listening, so a foreign cluster on the same network is detected.
- Watch: paints from the first frame and polls in the background, so a slow node never holds the screen.
- Watch: GPU and CPU utilization on every device row, and decode and prefill throughput per node.
- Watch: a streamed model's per-card residency in gigabytes, and a model shown as loading while it warms.
- Discovery: watch and the window start with no node and keep listening, so nodes started later appear and departed ones leave.

### Changed

- Project: rename atlas to lokpit.
