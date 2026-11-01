# Contributing

## Build and test

```sh
cargo build --release
cargo test --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all --check
cargo check --no-default-features --all-targets
```

On Linux the window links against the X11 and Wayland client libraries, `libxkbcommon-dev` and `libwayland-dev` on Debian and Ubuntu.  
`--no-default-features` builds `lokpit` alone, without the window and its display stack.

## What CI checks

The workflow runs on every push to `main` and on every pull request, with `RUSTFLAGS=-D warnings`.

| Job | Checks |
|---|---|
| build and test | formatting, Clippy on every target and feature, the tests, `cargo doc` with warnings denied, and the build without the window |
| minimum supported Rust version | `cargo check --all-targets` with Rust 1.95, the `rust-version` of `Cargo.toml` |
| no path dependencies | no `path =` dependency in `Cargo.toml` |
| dependencies | `cargo deny check` against `deny.toml` |

## Regenerate the images

The 2 images of the documentation, `docs/img/lokpit-tui.svg` and `docs/img/lokpit-gui.png`, are drawn by the test suite with the code the binaries run.
They come from a snapshot written in `src/screenshots.rs`, so they show no real address, host or model.

```sh
cargo test --release --all-features screenshots -- --ignored
```

The tests are ignored by default, and CI skips them.  
The window image needs a graphics adapter.
The terminal image needs none.

Regenerate both after a change to what the views draw.

## Layout

| Path | Holds |
|---|---|
| `src/bin/lokpit.rs` | the `lokpit` command: options, `watch`, `doctor`, `export` and exit statuses |
| `src/bin/lokpit-gui.rs` | the `lokpit-gui` command and its polling thread |
| `src/seeds.rs` | where addresses come from: `--node`, `--config` and the nodes heard |
| `src/discovery.rs` | the multicast listener, which never announces |
| `src/collect.rs` | the poll of a node, 1 route at a time |
| `src/model.rs` | the cluster snapshot and the types read from a node |
| `src/doctor.rs` | the 8 rules, each a pure function of a snapshot |
| `src/metrics.rs` | the OpenMetrics encoder |
| `src/tui.rs` | the terminal view |
| `src/app.rs`, `src/view.rs`, `src/theme.rs`, `src/icons.rs`, `src/icons/` | the window: the bar and the side panel, the cards, the palette and the icons |
| `src/screenshots.rs` | the snapshot and the tests that draw the images |
| `tests/devices.json` | a payload of `/api/distributed/devices` taken from a running node |
| `docs/` | the user documentation, each file a page of the site |

The core library knows neither ratatui nor egui.
Both views and `doctor` read the same snapshot, so they cannot disagree.

## Rules the code keeps

- lokpit listens on the discovery group and never sends to it.
- A round asks a node 1 route at a time, and times the round trip on `/health`, never on a separate ping.
- `/api/stage_perf`, `/api/distributed/stats` and `/api/distributed/recommend` are never requested.
- A rate of 0 from a node is unknown and prints `-`.
- A missing `serves` is a node that did not say, and an empty one is a node that serves nothing.
- A device reading that is absent prints `-`, never 0.
- No cluster energy total is emitted while a node reports none.
- Every rule keeps a series in the export, at 0 when it does not fire.
- No node address is compiled in.

A new rule gets a test that fires it and a test on a healthy cluster that keeps it quiet.

## Documentation

The pages under `docs/` follow the conventions of the loken documentation.
Check them with `dkt lint --enable site-annotation docs`.
