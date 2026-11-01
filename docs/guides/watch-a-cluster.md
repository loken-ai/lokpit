# Watch a cluster

Keep every node of a cluster in view, with its devices, its resident models, its requests and the findings of doctor.

## Before you start

<!-- site: widget checklist id=lokpit-watch-prereq -->
- [ ] `lokpit` is built, and `lokpit-gui` for the window, see [Install](../start/install.md).
- [ ] The configuration file of 1 node of the cluster, or the address of each node.
- [ ] This machine reaches each node on its HTTP port.
- [ ] For discovery: this machine shares a network with the nodes that carries multicast.
<!-- site: end -->

## Smallest configuration

`--config` reads the `[cluster]` block of the configuration file of a node.
lokpit takes the cluster name and the addresses of `advertise` and `join` from it, see [Configuration file](../reference/commands.md#configuration-file).

The cluster name lets lokpit tell a foreign cluster from its own.
Without it, every node heard counts as part of the cluster.

## Run it

<!-- site: widget tabs group=lokpit-view id=lokpit-watch-run -->
### Terminal

```sh
lokpit --config ~/.config/loken/config.toml
```

`r` starts a round at once.  
`m` switches layer time on and off.  
`q` or `Esc` leaves.

### Window

```sh
lokpit-gui --config ~/.config/loken/config.toml
```

`Refresh` starts a round at once.  
The chip `Layer time` switches layer time on and off.
<!-- site: end -->

`--every` sets the time between rounds, and a short value changes what the router of a node measures, see [Rounds](../start/concepts.md#rounds).

## Expected result

<!-- site: widget tabs group=lokpit-view id=lokpit-watch-result -->
### Terminal

![The terminal view of lokpit: the header of the cluster home, the block of the node desktop with its devices, placement and layer time, and the doctor panel with 2 findings](../img/lokpit-tui.svg)

The header gives the cluster name, the count of nodes online and the energy drawn.  
Each node gets a block: its id, its address, its health, its devices, its resident models with the layers on each device, and its requests in flight.  
The doctor panel lists the findings, or `nothing to report`.

### Window

![The window of lokpit: a card per node with its devices and placement, and the doctor panel at the right with 2 findings](../img/lokpit-gui.png)

The window draws 1 card per node, in as many columns as it fits, and the doctor panel as a side panel at the right.
The card gives the address, the health, the devices with their memory bar and the placement of the models.
<!-- site: end -->

[Views](../reference/views.md#panels) lists the parts of each.

A node named by `--node` or `--config` stays in view while it is down.
A node found by discovery leaves once it stops announcing and stops answering.
[Views](../reference/views.md) explains each line.

## Watch from a node

On a machine that runs a loken node, lokpit shares the discovery port with it.
`--no-discovery` turns listening off when the system refuses the shared port.

```sh
lokpit --config ~/.config/loken/config.toml --no-discovery
```

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `no multicast listening (...)` above the nodes | The view cannot join the discovery group. | Name the nodes with `--config` or `--node`. The view retries at every round. |
| A node shows `degraded` | `/api/cluster/state` or `/api/distributed/devices` failed. The red line names it. | Check the node and its loken version. |
| A node shows `offline` | The node gave no version on `/health`. | Check its address, its port and that it listens on an address this machine reaches. |
| A second machine with the same id never appears | lokpit keeps 1 address per node id. | Give each node its own `[cluster] node_id`. |
| `unexpected argument '--config' found` | `--config` comes after `watch`. | Put `--config` before the command. |
