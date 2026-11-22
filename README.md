# lokpit

lokpit watches a cluster of loken nodes from outside it.
It shows what each node holds and measures, names the inconsistencies the nodes cannot see themselves, and prints them as OpenMetrics.
It only listens for the nodes and only reads from them.

```sh
cargo build --release
target/release/lokpit --node 192.0.2.10:11435
```

![The terminal view of lokpit](docs/img/lokpit-tui.svg)

![The window of lokpit: a card per node and the findings of doctor in a side panel](docs/img/lokpit-gui.png)

## State

lokpit builds from source.
No release archive and no package exist.

| Command | What it does |
|---|---|
| `lokpit watch` | the terminal view, and the default command |
| `lokpit doctor` | the findings of 8 consistency rules, and their count as the exit status |
| `lokpit export` | 1 snapshot of the cluster as OpenMetrics text, on standard output, or served on `--listen ADDR` at `/metrics` |
| `lokpit-gui` | the same view in a window |

## Configuration file

`--config FILE` reads the `[cluster]` block of a node'"'"'s own configuration file.
lokpit takes `name`, `advertise` and `join` from it.
It signs its calls to the cluster routes with the `secret` of that block, the way a node does.
A file that holds a `secret` must not be readable by others: run `chmod 600` on it.

With a `secret`, lokpit sends its calls to the cluster routes on the encrypted cluster link of each node, as a node does.
It keeps 1 link per node, and opens it again once it closes.
Its other calls go in plain HTTP.
Without a `secret`, every call goes in plain HTTP.

| A node | What lokpit shows for its state |
|---|---|
| answers the link in clear HTTP | the peer answered in clear HTTP: it runs a version without the link, or has no cluster secret |
| holds another secret | the peer refused the link: it holds another cluster secret |
| holds a secret while lokpit has none | the node answers `426` |

## Documentation

- [Overview](https://loken-ai.github.io/lokpit/overview/), [Install](https://loken-ai.github.io/lokpit/install/), [First run](https://loken-ai.github.io/lokpit/first-run/) and [Concepts](https://loken-ai.github.io/lokpit/concepts/)
- Guides: [Watch a cluster](https://loken-ai.github.io/lokpit/watch-a-cluster/), [Diagnose a cluster](https://loken-ai.github.io/lokpit/diagnose-a-cluster/), [Measure layer time](https://loken-ai.github.io/lokpit/measure-layer-time/), [Export the metrics](https://loken-ai.github.io/lokpit/export-metrics/)
- Reference: [Commands](https://loken-ai.github.io/lokpit/commands/), [Doctor rules](https://loken-ai.github.io/lokpit/doctor-rules/), [Metrics](https://loken-ai.github.io/lokpit/metrics/), [Views](https://loken-ai.github.io/lokpit/views/), [Node routes](https://loken-ai.github.io/lokpit/node-routes/)

## Contributing

The build, the tests, the images and the layout of the repository are in [CONTRIBUTING.md](https://github.com/loken-ai/lokpit/blob/main/CONTRIBUTING.md).

## Licence

MIT or Apache-2.0, at your option.
