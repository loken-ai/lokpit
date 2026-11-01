# Install

lokpit builds from source into 2 binaries, `lokpit` for the terminal and `lokpit-gui` for the window.
No release archive and no package exist.

## Before you start

<!-- site: widget checklist id=lokpit-install-prereq -->
- [ ] A Rust toolchain with `cargo`, version 1.95 or later.
- [ ] The repository, from `https://github.com/loken-ai/lokpit`.
- [ ] For the window on Linux: the X11 and Wayland client libraries, `libxkbcommon-dev` and `libwayland-dev` on Debian and Ubuntu.
- [ ] For the terminal alone: nothing beyond the toolchain.
- [ ] A loken node with a `[cluster]` block, reachable over HTTP from this machine.
<!-- site: end -->

## Build

<!-- site: widget tabs group=lokpit-build id=lokpit-install-build -->
### Terminal and window

```sh
git clone https://github.com/loken-ai/lokpit
cd lokpit
cargo build --release
```

The default feature `gui` builds `lokpit-gui` beside `lokpit`.

### Terminal only

```sh
git clone https://github.com/loken-ai/lokpit
cd lokpit
cargo build --release --no-default-features
```

The build leaves out the window and its display libraries.
It suits a machine that runs `lokpit export` or `lokpit doctor` as a service.
<!-- site: end -->

The binaries are `target/release/lokpit` and `target/release/lokpit-gui`.

## Verify

<!-- site: widget checklist id=lokpit-install-verify -->
- [ ] `target/release/lokpit --version` prints `lokpit 0.1.0`.
- [ ] `target/release/lokpit --help` lists `watch`, `doctor` and `export`.
- [ ] `target/release/lokpit-gui --version` prints `lokpit-gui 0.1.0`, for the default build.
<!-- site: end -->

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `cannot be built because it requires rustc 1.95 or newer` | The toolchain is older than the package requires. | `rustup update`, or install 1.92 or later. |
