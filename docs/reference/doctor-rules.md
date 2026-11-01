# Doctor rules

lokpit runs 8 rules over each round of the cluster.
`lokpit doctor` prints their findings, the doctor panel of both views shows them, and `lokpit export` counts them in `lokpit_doctor_findings`.

## Rules

<!-- site: widget table id=lokpit-doctor-rules -->
| Rule | Finding | Fires when | Detail | What it means |
|---|---|---|---|---|
| `foreign-cluster` | `Another cluster is announcing itself on this network` | An announcement carries a cluster name other than the `[cluster] name` of `--config` | `NAME announcing at URL`, 1 finding per foreign cluster | Every node drops an announcement of another name without a word, so only a listener sees it. Without a cluster name lokpit counts every announcement as its own and the rule stays at 0 |
| `duplicate-node-id` | `Two nodes share one id, so each hides the other` | 2 addresses polled give the same node id | `ID at URL, URL` | A node filters its own announcements on its id, so each of the pair hides the other. lokpit merges addresses that give the same id into 1 node before the rules run, so a live poll keeps this rule at 0 and shows only the first address |
| `asymmetric-membership` | `The nodes do not all see each other` | A node that publishes a peer view lacks an online node of the round in it | `ID does not see ID`, 1 finding per missing pair | A partition where both halves still answer the observer |
| `no-peer-view` | `A node does not report who it sees` | An online node gives its cluster state and an empty or absent peer view | `URL publishes no peer view` | The build of the node predates the peers route, and `asymmetric-membership` cannot check it |
| `catalogue-silent` | `A node publishes no catalogue` | The cluster state of a node has no `serves` field, or a null one | `ID publishes no catalogue` | The router prices that node on its resident models alone. An empty list is a catalogue and fires nothing |
| `partial-energy` | `Energy is reported on part of the cluster only` | 1 online node or more reports no energy, and fewer than all the nodes polled | `reporting disabled on URL, URL, so any cluster total is partial` | Any cluster total is partial. Energy off on every node fires nothing |
| `not-clustered` | `A node answers but is not in a cluster` | A node gives a version on `/health` and no cluster state | `URL answers but has no [cluster] block` | The node runs without a `[cluster]` block |
| `version-skew` | `The nodes run different versions` | The nodes that gave a version on `/health` give more than 1 | the versions, sorted and separated by commas | The nodes run different loken builds |
<!-- site: end -->

A node is named by its id in the detail of `catalogue-silent`, or by its address until it has given one.
The other details name nodes by their address, except `duplicate-node-id` and `asymmetric-membership`, which give the id.

Nodes that hold different models fire no rule, see [Findings](../start/concepts.md#findings).

## Output

`lokpit doctor` prints 1 line per finding on standard output, the finding then the detail:

```
Another cluster is announcing itself on this network: staging announcing at http://192.0.2.40:11435
A node does not report who it sees: http://192.0.2.10:11435 publishes no peer view
```

The lines follow the order of the table.
A round with no finding prints nothing.
The doctor panel then shows `nothing to report` in the terminal and `Nothing to report` in the window.

## Exit status

`lokpit doctor` exits with the count of findings, up to 255.
1 rule can give several findings.

| Status | Meaning |
|---|---|
| `0` | no finding |
| `1` to `255` | that many findings, 255 for 255 or more |
| `2` | also the status when no node was found or the `--config` file failed, with a message on standard error |

A status of 2 with nothing on standard error is 2 findings.

## Act on a finding

<!-- site: widget table id=lokpit-doctor-actions -->
| Rule | Act |
|---|---|
| `foreign-cluster` | Check that the node at the address is meant to run apart. A node joins the cluster whose `[cluster] name` it carries. |
| `duplicate-node-id` | Give each node its own `[cluster] node_id`. |
| `asymmetric-membership` | Check the network between the 2 nodes, and the `advertise` and `join` keys of each. |
| `no-peer-view` | Bring the node to a loken build that serves `/api/cluster/peers`. |
| `catalogue-silent` | Compare the loken version of the node with the others. The router prices the node on its resident models until it publishes `serves`. |
| `partial-energy` | Read no cluster energy total until every node reports energy. `lokpit export` emits none meanwhile. |
| `not-clustered` | Add a `[cluster]` block to the configuration of the node and restart it. |
| `version-skew` | Bring every node to 1 loken version. |
<!-- site: end -->

The keys of `[cluster]` are in the [configuration of loken](https://github.com/loken-ai/loken/blob/main/docs/CONFIGURATION.md#cluster).
