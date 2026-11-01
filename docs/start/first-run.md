# First run

Open the view on 1 node, let lokpit find the others and ask doctor what is wrong.

## Before you start

<!-- site: widget checklist id=lokpit-first-run-prereq -->
- [ ] `lokpit` is built, see [Install](install.md).
- [ ] A loken node answers on its address, as `192.0.2.10:11435`.
- [ ] The node runs with a `[cluster]` block in its configuration.
<!-- site: end -->

## Run it

<!-- site: widget steps id=lokpit-first-run-steps -->
1. Open the terminal view on the node.
   A bare `host:port` is read as `http://host:port`.

   ```sh
   lokpit --node 192.0.2.10:11435
   ```

2. Read the line of the node.
   It gives the node id, the address, `online`, the round trip in milliseconds and the loken version.
   An example line, for a node with the id `desktop`:

   ```
   desktop         http://192.0.2.10:11435       online       3ms  0.1.0
   ```

   Until the first round ends, the line gives the address in place of the id, `unknown`, and `-` for the round trip and the version.
   The other nodes of the cluster appear as they announce themselves.

3. Press `r` to poll at once, then `q` to leave.

4. Ask doctor for the findings, then read the exit status.

   ```sh
   lokpit --node 192.0.2.10:11435 doctor
   echo $?
   ```
<!-- site: end -->

`--node`, `--config` and `--no-discovery` go before the command.

## Expected result

<!-- site: widget replay id=lokpit-first-run-replay -->
```
$ lokpit --node 192.0.2.10:11435 doctor
$ echo $?
0
$ lokpit --node 192.0.2.10:11435 --node 192.0.2.11:11435 doctor
The nodes run different versions: 0.3.0, 0.4.0
$ echo $?
1
```
<!-- site: end -->

A cluster with nothing to report prints nothing and exits 0.
Each finding is a line, the rule as a sentence then what lokpit saw.
The exit status is the count of findings.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `no nodes: pass --node URL, or --config with a [cluster] block` | `doctor` or `export` got no address and heard no announcement while it listened. | Pass `--node`, or `--config` with the configuration of a node. |
| `no nodes: pass --node URL, --config with a [cluster] block, or drop --no-discovery` | The view got no address and was told not to listen. | Pass `--node` or `--config`, or drop `--no-discovery`. |
| `unexpected argument '--node' found` | `--node` comes after the command. | Put `--node`, `--config` and `--no-discovery` before `watch`, `doctor` or `export`. |
| `no multicast listening (...); seeds only` | `doctor` or `export` cannot join the discovery group on this machine. | Name the nodes with `--node` or `--config`. |
| `no multicast listening (...)` at the top of the view | The view cannot join the discovery group. | Name the nodes. The view retries at every poll. |
| `listening for announcements` and no node | No node has announced itself yet. | Check that the node has a `[cluster]` block and shares the network, or name it with `--node`. |
| The node shows `offline` and a red line holding `/health: error sending request` | The node does not answer on that address. | Check the address and the port, and that the node listens on an address this machine reaches. |
| `No such file or directory (os error 2)` | The file given to `--config` does not exist. | Give the path of the configuration file of a node. |
| `TOML parse error at line ...` | The file given to `--config` is not valid TOML. | Fix the line it names. |
