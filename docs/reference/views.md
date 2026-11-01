# Views

`lokpit watch` draws the cluster in a terminal, and `lokpit-gui` draws it in a window.
Both draw the same round, and their doctor panels run the same rules.

## Keys of the terminal view

| Key | Effect |
|---|---|
| `q` | Leaves the view. |
| `Esc` | Leaves the view. |
| `r` | Starts a round at once. |
| `m` | Switches layer time on or off on every node polled. |

A view that switched layer time on switches it off on the nodes when it closes.

## Controls of the window

| Control | Effect |
|---|---|
| `Refresh` | Starts a round at once. |
| `Layer time` | Switches layer time on or off on every node polled. The chip takes the accent color while layer time is on. |

The top bar holds the controls at its right.
At its left it gives the count of nodes polled, the time between rounds and the age of the last round: `polling...`, `just now` or `Ns ago`.

The window below shows an example cluster `home` of 2 nodes, 1 of them offline, and a second cluster `staging` on the same network.

<!-- site: widget annotated pins="25,3 87,3 21,9 30,14.5 31.4,25.8 28,39.5 56,35 22,81 32,92 85.4,8.7" id=lokpit-views-window -->
![The window of lokpit: the top bar, the header of the cluster home, the block of another cluster, a card per node with its devices, placement and layer time, and the doctor panel at the right with 2 findings](../img/lokpit-gui.png)

1. **Top bar**: the pills give the count of nodes polled, the time between rounds and the age of the last round.
2. **Controls**: the chip `Layer time` and the button `Refresh`.
3. **Header of the cluster**: the cluster name, the pill `N of M online`, green when every node is online and amber otherwise, and the energy pill, marked `(partial)` when a node reports none.
4. **Another cluster**: the name and the address of each foreign cluster heard announcing.
5. **Card of a node**: the address, the health pill at the right, then the round trip, the loken version, the generations in flight and the lanes.
6. **Device**: the type pill, green when the device is available, the name and the index, the memory bar, then the load, the temperature, and the power draw with its limit.
7. **Red band**: the route that failed and the error, here on a node that gave no version on `/health`.
8. **Placement**: the model, its count of layers and the run of layers on each device.
9. **Layer time**: the milliseconds to issue each layer, per token, 3 cells a row.
10. **Doctor**: the pill `clear` or `N found`, then 1 block per finding, the sentence of the rule over its detail.
<!-- site: end -->

## Panels

The terminal view has 3 panels, and the window has 4 areas.

<!-- site: widget table id=lokpit-views-panels -->
| Panel | What it holds |
|---|---|
| The header | the cluster name, or `cluster`, the count of nodes online, and the energy of the cluster in joules once a node reports any, marked `(partial)` when a node reports none. The window draws it above the cards |
| `nodes` | the terminal view: 1 block per node, and the keys in its title |
| The cards | the window: 1 card per node, in as many columns as the window fits |
| `doctor` | the terminal view: 1 line per finding, or `nothing to report` |
| `Doctor` | the window: a side panel at the right, with the pill `clear` or `N found`, 1 block per finding, or `Nothing to report` |
<!-- site: end -->

The window adds a block `Another cluster on this network` above the cards when it hears one.
The terminal view reports the same cluster as a finding of doctor.

## The card of a node in the window

A card holds the address of the node, with its health at the right: `online`, `degraded` or `offline`.
Under it come the round trip, the loken version and `N in flight, M lane(s)`, as far as the node gave them.

| Part | What it holds | Shown when |
|---|---|---|
| A device | the type, the name and the index, then `Memory` with a bar, then the load, the temperature and the power draw, `-` where the device gives no reading | the node reports devices |
| `no capacity reported` | the device gives no memory size or no free memory | the device reports no capacity or no free memory |
| `no devices reported` | the node reported no device | the node reports none |
| A red band | the route that failed and the error | a route counted for health failed |
| `PLACEMENT` | the model, its count of layers, and the layers of each device | the node reports its placement |
| `LAYER TIME` | the milliseconds to issue each layer, per token, 3 cells a row | layer time is on and the node decoded |
| `measuring layer time: nothing decoded yet` | layer time is on and no token was decoded since | layer time is on |

The memory bar is green up to 70%, amber up to 90%, and red above.
The card shows no decode and prefill rate, no request in flight by model and no memory per device of a placement, which the terminal block does.

## The block of a node in the terminal

```
desktop         http://192.0.2.10:11435       online       3ms  0.1.0
    3 in flight, 1 lane(s)
    CUDA:0 NVIDIA GeForce RTX 5070 Ti      10.0/16.0  GB    71%    61C    214W
    CUDA:1 NVIDIA GeForce RTX 5060 Ti       1.0/16.0  GB     4%    38C     12W
    CPU:2 CPU (20 cores)                     -/62.0  GB      -      -       -
    qwen3:8b - 36 layers
        CUDA:0 L0-23 (24 layers)  3.0 GB
        CUDA:1 L24-35 (12 layers)  1.5 GB
    qwen3:8b: ms to issue each layer, per token
        L00 CUDA0   0.094  L01 CUDA0   0.094  L02 CUDA0   0.094  L03 CUDA0   0.094  L04 CUDA0   0.094  L05 CUDA0   0.094
```

<!-- site: widget table id=lokpit-views-lines -->
| Line | What it holds | Shown when |
|---|---|---|
| The title | the node id, or the address until the node gives one, the address, the health, the round trip and the loken version | always |
| `N in flight, M lane(s)` | the generations in flight and the lanes the node reports | the node gave its cluster state |
| `D tok/s decode, P tok/s prefill` | the rates the node measured, `-` for one never measured | the node measured 1 of the 2 |
| `STATE MODEL (xN)` | the requests in flight, grouped by state and model | requests are in flight |
| `TYPE:ID NAME USED/TOTAL GB UTIL TEMP POWER` | 1 line per device: memory in use, compute load, temperature and power draw, `-` where the device gives no reading | the node reports devices |
| `no devices reported` | the node reported no device | the node reports none |
| `MODEL - N layers` | a resident model and its count of layers, or what a render says of itself, or the device of a model without layers | a model is resident |
| `TYPE:ID LFIRST-LAST (N layers)  SIZE GB` | a run of layers of the model on 1 device, the last layer included, and the memory it holds | the node reports its placement |
| a red line | the route that failed and the error | a route counted for health failed |
| `MODEL: ms to issue each layer, per token` | 6 cells a line, each the layer, its device and its milliseconds per token | layer time is on and the node decoded |
| `measuring layer time: nothing decoded yet` | layer time is on and no token was decoded since | layer time is on |
<!-- site: end -->

The health is `online`, `degraded`, `offline` or `unknown`, see [Concepts](../start/concepts.md#health).
The window draws no node before its first round, so only the terminal view shows `unknown`.

## Notes

The terminal view shows a note above the nodes.
The window shows it at the top of the doctor panel, and writes the second one as `Listening for announcements.` in the area of the cards.

| Note | Meaning |
|---|---|
| `no multicast listening (...)` | The view cannot join the discovery group and retries at every round. |
| `listening for announcements` | No node is named and none has announced itself yet. The window also writes it until its first round ends. |
