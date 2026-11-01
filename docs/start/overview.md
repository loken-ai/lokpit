# lokpit

A monitor for a cluster of loken nodes, in a terminal or a window.
It draws what each node holds and measures, and reports where the nodes disagree.

> [!NOTE]
> lokpit never announces itself and only reads from the nodes.
> The one write is layer time, which lokpit switches on at your request and off when the view closes.

<!-- site: widget carousel id=lokpit-overview-screens zoom -->
![The window of lokpit: the top bar, the header of the cluster home, a card per node with its devices and placement, and the doctor panel at the right with 2 findings](../img/lokpit-gui.png)

`lokpit-gui` draws 1 card per node and lists the findings of doctor in a side panel.

---

![The terminal view of lokpit: the header of the cluster home, the block of the node desktop with its devices, placement and layer time, and the doctor panel with 2 findings](../img/lokpit-tui.svg)

`lokpit watch` draws the same round in a terminal, with its keys in the title of the `nodes` panel.
<!-- site: end -->

## Run it

```sh
lokpit --node 192.0.2.10:11435
lokpit --config ~/.config/loken/config.toml doctor
lokpit --config ~/.config/loken/config.toml export
lokpit-gui --config ~/.config/loken/config.toml
```

The first command opens the terminal view.  
`doctor` prints the findings and exits with their count.  
`export` prints the cluster as OpenMetrics text.  
`lokpit-gui` opens the same view in a window.

## What it does

<!-- site: widget table id=lokpit-overview-capabilities -->
| Capability | Interface | State |
|---|---|---|
| Terminal view of every node, its devices, its resident models and its requests in flight | `lokpit`, `lokpit watch` | Runs |
| The same view in a window | `lokpit-gui` | Runs, built by default |
| 8 consistency rules, each finding as a sentence | `lokpit doctor`, the doctor panel of both views | Runs, 7 rules fire on a live poll, see [Doctor rules](../reference/doctor-rules.md) |
| Exit status for a script | `lokpit doctor` | Runs, the count of findings |
| OpenMetrics text of what only an observer measures | `lokpit export` | Runs, 1 snapshot on standard output |
| Nodes found by listening to their announcements | the discovery group, `--no-discovery` | Runs, listens and never announces |
| Nodes named by hand or read from a node's own configuration | `--node`, `--config` | Runs |
| Another cluster on the same network | the `foreign-cluster` rule | Runs when `--config` names the cluster |
| Time to issue each layer of a resident model, per token | `m` in the terminal, the `Layer time` chip in the window | Runs on nodes that serve `/api/layer_perf` |
<!-- site: end -->
