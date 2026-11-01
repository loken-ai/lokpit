# Measure layer time

See what each layer of a resident model costs a node per decoded token, and on which device it runs.

## Before you start

<!-- site: widget checklist id=lokpit-layer-time-prereq -->
- [ ] A view of the cluster is open, see [Watch a cluster](watch-a-cluster.md).
- [ ] The nodes serve `/api/layer_perf`.
- [ ] A model is resident on the node, and requests decode on it.
<!-- site: end -->

> [!WARNING]
> Layer time costs every node a device synchronisation per stage while it is on.
> Switch it on to look, and off once you have read it.

## Run it

<!-- site: widget tabs group=lokpit-view id=lokpit-layer-time-run -->
### Terminal

1. Press `m` in `lokpit watch`.
2. Send a request that decodes on the node.
3. Press `m` again to switch it off, or `q` to leave.

### Window

1. Press the chip `Layer time` in the top bar of `lokpit-gui`.
   The chip takes the accent color while layer time is on.
2. Send a request that decodes on the node.
3. Press the chip again, or close the window.
<!-- site: end -->

lokpit switches layer time on for every node it polls, and for every node that joins while it is on.
The view switches it off on those nodes when it closes.

## Expected result

Under the placement of the model, the node gains the line `MODEL: ms to issue each layer, per token` and rows of cells.
The terminal block holds 6 cells a row, and the card of the window holds 3, under the caption `LAYER TIME`.
Each cell gives the layer, its device and the milliseconds the node spends issuing it, per token.
The example below shows the terminal block of a model of 36 layers split over 2 cards, with illustrative values.

```
qwen3:8b: ms to issue each layer, per token
    L00 CUDA0   0.094  L01 CUDA0   0.094  L02 CUDA0   0.094  L03 CUDA0   0.094  L04 CUDA0   0.094  L05 CUDA0   0.094
    L06 CUDA0   0.094  L07 CUDA0   0.094  L08 CUDA0   0.094  L09 CUDA0   0.094  L10 CUDA0   0.094  L11 CUDA0   0.094
    L12 CUDA0   0.094  L13 CUDA0   0.094  L14 CUDA0   0.094  L15 CUDA0   0.094  L16 CUDA0   0.094  L17 CUDA0   0.094
    L18 CUDA0   0.094  L19 CUDA0   0.094  L20 CUDA0   0.094  L21 CUDA0   0.094  L22 CUDA0   0.094  L23 CUDA0   0.094
    L24 CUDA1   0.128  L25 CUDA1   0.128  L26 CUDA1   0.128  L27 CUDA1   0.128  L28 CUDA1   0.128  L29 CUDA1   0.128
    L30 CUDA1   0.128  L31 CUDA1   0.128  L32 CUDA1   0.128  L33 CUDA1   0.128  L34 CUDA1   0.128  L35 CUDA1   0.128
```

[Views](../reference/views.md#the-block-of-a-node-in-the-terminal) shows the whole block of a node.

A layer on a card returns once its work is queued.
A layer on the host returns once its work is done.
A tail of layers on the host reads as a run of larger cells.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `measuring layer time: nothing decoded yet` | Layer time is on and the node decoded no token since. | Send a request that decodes on that node. |
| No row and no message under a node | The node does not serve `/api/layer_perf`. | Bring the node to a loken build that serves it. |
