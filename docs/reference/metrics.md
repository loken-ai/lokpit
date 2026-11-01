# Metrics

`lokpit export` runs 1 round and prints the cluster as OpenMetrics text on standard output.
The text holds what only an observer measures, and no copy of the counters of a node.

## Families

<!-- site: widget table id=lokpit-metrics-families -->
| Metric | Type | Labels | Value | Present for |
|---|---|---|---|---|
| `lokpit_node_up` | gauge | `cluster`, `node` | 1 when the node is `online`, 0 when it is `degraded` or `offline` | every node polled |
| `lokpit_node_rtt_ms` | gauge | `cluster`, `node` | milliseconds of the `/health` request, from sending to the start of the answer | every node that answered `/health` |
| `lokpit_node_busy` | gauge | `cluster`, `node` | generations in flight, the `busy` field of the cluster state | every node that gave its cluster state |
| `lokpit_node_energy_joules_total` | counter | `cluster`, `node` | joules the node attributes to requests, `energy.total_j` of `/api/distributed/devices` | every node that reports energy |
| `lokpit_cluster_energy_joules_total` | counter | `cluster` | the sum of the energy of the nodes | the cluster, only when every node polled reports energy |
| `lokpit_doctor_findings` | gauge | `cluster`, `rule` | the count of findings of the rule in the round | each of the 8 rules, 0 included |
<!-- site: end -->

A family with no sample is left out, with its `HELP` and `TYPE` lines.
A node that reports no energy has no energy sample, never a 0.
The text ends with `# EOF`.

## Labels

| Label | Value |
|---|---|
| `cluster` | the `[cluster] name` of the `--config` file, or `unknown` |
| `node` | the address polled, as `http://host:port` |
| `rule` | the name of a rule, as `version-skew`, see [Doctor rules](doctor-rules.md) |

Every sample carries `cluster`, since 2 clusters can share a network.
The membership and the versions of the cluster reach the text as the findings of `asymmetric-membership`, `no-peer-view` and `version-skew`.

## Example

```
# HELP lokpit_node_up 1 when the observer reached the node.
# TYPE lokpit_node_up gauge
lokpit_node_up{cluster="home",node="http://192.0.2.10:11435"} 1
lokpit_node_up{cluster="home",node="http://192.0.2.11:11435"} 1
# HELP lokpit_node_rtt_ms Round trip on the request already being made, as the observer measures it.
# TYPE lokpit_node_rtt_ms gauge
lokpit_node_rtt_ms{cluster="home",node="http://192.0.2.10:11435"} 1.734512
lokpit_node_rtt_ms{cluster="home",node="http://192.0.2.11:11435"} 0.912874
# HELP lokpit_node_busy Generations the node reports in flight.
# TYPE lokpit_node_busy gauge
lokpit_node_busy{cluster="home",node="http://192.0.2.10:11435"} 1
lokpit_node_busy{cluster="home",node="http://192.0.2.11:11435"} 0
# HELP lokpit_node_energy_joules_total Energy the node attributes to requests, where it reports any.
# TYPE lokpit_node_energy_joules_total counter
lokpit_node_energy_joules_total{cluster="home",node="http://192.0.2.10:11435"} 3290.7
# HELP lokpit_doctor_findings Inconsistencies, by rule.
# TYPE lokpit_doctor_findings gauge
lokpit_doctor_findings{cluster="home",rule="asymmetric-membership"} 0
lokpit_doctor_findings{cluster="home",rule="catalogue-silent"} 0
lokpit_doctor_findings{cluster="home",rule="duplicate-node-id"} 0
lokpit_doctor_findings{cluster="home",rule="foreign-cluster"} 0
lokpit_doctor_findings{cluster="home",rule="no-peer-view"} 0
lokpit_doctor_findings{cluster="home",rule="not-clustered"} 0
lokpit_doctor_findings{cluster="home",rule="partial-energy"} 1
lokpit_doctor_findings{cluster="home",rule="version-skew"} 0
# EOF
```

The second node reports no energy.
The cluster total is absent and `partial-energy` counts 1.

## Exit status

| Status | Meaning |
|---|---|
| `0` | the text was printed |
| `2` | no node was found, or the `--config` file failed, with a message on standard error |
