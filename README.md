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

lokpit 0.1.0 builds from source.
No release archive and no package exist.

| Command | What it does |
|---|---|
| `lokpit watch` | the terminal view, and the default command |
| `lokpit doctor` | the findings of 8 consistency rules, and their count as the exit status |
| `lokpit export` | 1 snapshot of the cluster as OpenMetrics text, on standard output |
| `lokpit-gui` | the same view in a window |

## Documentation

- [Overview](docs/start/overview.md), [Install](docs/start/install.md), [First run](docs/start/first-run.md) and [Concepts](docs/start/concepts.md)
- Guides: [Watch a cluster](docs/guides/watch-a-cluster.md), [Diagnose a cluster](docs/guides/diagnose-a-cluster.md), [Measure layer time](docs/guides/measure-layer-time.md), [Export the metrics](docs/guides/export-metrics.md)
- Reference: [Commands](docs/reference/commands.md), [Doctor rules](docs/reference/doctor-rules.md), [Metrics](docs/reference/metrics.md), [Views](docs/reference/views.md), [Node routes](docs/reference/node-routes.md)

## Contributing

The build, the tests, the images and the layout of the repository are in [CONTRIBUTING.md](https://github.com/loken-ai/lokpit/blob/main/CONTRIBUTING.md).

## Licence

MIT or Apache-2.0, at your option.
