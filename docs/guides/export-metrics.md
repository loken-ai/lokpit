# Export the metrics

Get what only an observer measures as OpenMetrics text: the round trips, the energy of the cluster and the findings of doctor.

## Before you start

<!-- site: widget checklist id=lokpit-export-prereq -->
- [ ] `lokpit` is built, see [Install](../start/install.md). The terminal build is enough.
- [ ] The configuration file of 1 node of the cluster, or the address of each node.
- [ ] A collector that reads metrics from a file, for a regular export.
<!-- site: end -->

`lokpit export` runs 1 round, prints the text on standard output and exits.
It serves no HTTP endpoint.

## Smallest configuration

`--config` reads the `[cluster]` block of a node, see [Configuration file](../reference/commands.md#configuration-file).
Its `name` becomes the label `cluster` of every sample, `unknown` without it.

## Run it

<!-- site: widget steps id=lokpit-export-steps -->
1. Print 1 snapshot.

   ```sh
   lokpit --config ~/.config/loken/config.toml export
   ```

2. Write it to a file on a schedule, through a temporary file so that a reader never sees half of it.

   ```sh
   while true; do
     lokpit --config ~/.config/loken/config.toml export > "$DIR/lokpit.prom.tmp" &&
       mv "$DIR/lokpit.prom.tmp" "$DIR/lokpit.prom"
     sleep 30
   done
   ```

3. Point the collector at `$DIR`.
<!-- site: end -->

Each export polls every node once.
Keep the period at or above the default of `--every` in [Commands](../reference/commands.md#options), since the router of a node times `/api/cluster/state`.

## Expected result

<!-- site: widget replay id=lokpit-export-replay -->
```
$ lokpit --config ~/.config/loken/config.toml export | grep -e '^lokpit_node_up' -e '^# EOF'
lokpit_node_up{cluster="home",node="http://192.0.2.10:11435"} 1
lokpit_node_up{cluster="home",node="http://192.0.2.11:11435"} 1
# EOF
```
<!-- site: end -->

The filter keeps the samples of `lokpit_node_up` and the last line of the text.
[Metrics](../reference/metrics.md) holds a full export, with every family and the 8 samples of `lokpit_doctor_findings`.
`lokpit_doctor_findings` stays at 0 for a rule that does not fire, so an alert tells a quiet rule from a broken export.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `no nodes: pass --node URL, or --config with a [cluster] block` and status 2 | No address was given and no node was heard. | Pass `--config` or `--node`. |
| Every sample has `cluster="unknown"` | No cluster name. | Pass a `--config` whose `[cluster]` block has `name`. |
| `lokpit_cluster_energy_joules_total` is absent | A node reports no energy. | Read `partial-energy` in the same export. |
| `lokpit_node_up` is 0 for a node that answers | The node is `degraded`: `/api/cluster/state` or `/api/distributed/devices` failed. | Open the view and read the red line of the node. |
| Nothing listens on `127.0.0.1:9800` | `--listen` is accepted and unused. | Read the text from standard output. |
