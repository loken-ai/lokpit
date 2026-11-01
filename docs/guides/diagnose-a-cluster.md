# Diagnose a cluster

Get the inconsistencies of a cluster as sentences, and their count as an exit status for a script.

## Before you start

<!-- site: widget checklist id=lokpit-diagnose-prereq -->
- [ ] `lokpit` is built, see [Install](../start/install.md). The terminal build is enough.
- [ ] The configuration file of 1 node of the cluster, or the address of each node.
- [ ] This machine reaches each node on its HTTP port.
<!-- site: end -->

## Smallest configuration

`--config` reads the `[cluster]` block of a node, see [Configuration file](../reference/commands.md#configuration-file).
Its `name` turns on the rule `foreign-cluster`.

## Run it

<!-- site: widget steps id=lokpit-diagnose-steps -->
1. Run doctor against the cluster.
   It listens for announcements once, polls every node once and prints 1 line per finding.

   ```sh
   lokpit --config ~/.config/loken/config.toml doctor
   ```

2. Read the exit status.

   ```sh
   echo $?
   ```

3. Look up each finding in [Doctor rules](../reference/doctor-rules.md#act-on-a-finding) and act on it.

4. Run doctor again until it prints nothing and exits 0.
<!-- site: end -->

## Expected result

<!-- site: widget replay id=lokpit-diagnose-replay -->
```
$ lokpit --config ~/.config/loken/config.toml doctor
A node does not report who it sees: http://192.0.2.11:11435 publishes no peer view
A node answers but is not in a cluster: http://192.0.2.12:11435 answers but has no [cluster] block
$ echo $?
2
```
<!-- site: end -->

Each line gives the rule as a sentence, then what lokpit saw.
The exit status is the count of findings, here 2.

## In a script

```sh
lokpit --config ~/.config/loken/config.toml doctor > findings.txt 2> errors.txt
status=$?
if [ "$status" -ne 0 ]; then
  cat findings.txt errors.txt
fi
```

A status of 2 means 2 findings, or no node found or a `--config` file that failed.
A message on standard error tells the second case apart.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `no nodes: pass --node URL, or --config with a [cluster] block` | No address was given and no node was heard. | Pass `--config` or `--node`. |
| `no multicast listening (...); seeds only` | Doctor cannot join the discovery group on this machine. | Nothing. Doctor polls the addresses it was given, and `foreign-cluster` cannot fire. |
| `foreign-cluster` never fires | No cluster name, so every announcement counts as this cluster. | Pass a `--config` whose `[cluster]` block has `name`. |
| `The nodes do not all see each other` names a pair | A partition that both halves still answer. | Check the network between the 2 nodes and their `advertise` and `join`. |
| `A node answers but is not in a cluster` | The node runs without a `[cluster]` block. | Add the block and restart the node. |
