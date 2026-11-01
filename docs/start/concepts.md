# Concepts

## Observer

lokpit is an observer.
It stands outside the cluster, reads every node and compares what they say.
A node answers what it is and whom it sees, and no node answers whether the nodes agree.

```mermaid
flowchart LR
    N1["node A"] -. "multicast announcement" .-> L["lokpit"]
    N2["node B"] -. "multicast announcement" .-> L
    L -- "HTTP reads, 1 route at a time" --> N1
    L -- "HTTP reads, 1 route at a time" --> N2
    L --> V["views, doctor, export"]
```

## Where the nodes come from

lokpit takes the addresses of the nodes from 3 sources, and polls their union.

| Source | Option | A node found this way |
|---|---|---|
| The command line | `--node URL`, repeated | stays in the view, shown unreached while it is down |
| The configuration of a node | `--config PATH`, its `[cluster]` keys `advertise` and `join` | stays in the view |
| The announcements of the nodes | on unless `--no-discovery` | leaves the view once it stops announcing and stops answering |

`--config` also gives the cluster name, from `[cluster] name`.
Without a cluster name, every announcement heard counts as part of the cluster.

2 addresses that give the same node id are 1 node.
lokpit keeps the first address that reached it.

## Rounds

A round reads every node once.
`--every` sets the time between rounds of a view, 5 seconds by default.
`doctor` and `export` listen for announcements once, run 1 round and exit.

lokpit asks the nodes one after the other, and the routes of a node one after the other.
A node that gives no version on `/health` is asked nothing else in that round.
The rules of doctor then run over the snapshot of the whole round.

```mermaid
sequenceDiagram
    participant N as node
    participant L as lokpit
    participant D as doctor
    N-->>L: announcement with cluster name, id and address
    loop every node, 1 after the other
        L->>N: GET /health
        N-->>L: version and uptime
        alt no version
            Note over L: offline, asked nothing else
        else a version
            L->>N: GET cluster state, peers, devices
            N-->>L: id, catalogue, peer view, devices, energy
            L->>N: GET layer_perf, models loaded, inflight
            N-->>L: layer time, placement, requests in flight
            Note over L: online if state and devices answered, else degraded
        end
    end
    L->>D: the snapshot of the round
    D-->>L: 1 finding per inconsistency
```

The views draw the snapshot and the findings, `doctor` prints the findings, and `export` counts them.
[Node routes](../reference/node-routes.md#routes-read-in-a-round) lists what each route gives.

The router of a node prices a hand-over on the round trip of `/api/cluster/state`.
A short `--every` adds load to that route and changes what the router measures.

## Health

| Word | The node |
|---|---|
| `online` | answered `/health`, `/api/cluster/state` and `/api/distributed/devices` |
| `degraded` | answered `/health`, but `/api/cluster/state` or `/api/distributed/devices` failed |
| `offline` | gave no version on `/health` |
| `unknown` | is named and not polled yet. Only the terminal view draws it, before its first round |

## Unknown is not zero

A node publishes 0 for a rate it never measured.
lokpit prints `-` for it, never `0 tok/s`.  
A device with no reading of free memory, temperature or power prints `-` in that column.  
A node that does not say what it serves is not a node that serves nothing.
The first is the finding `catalogue-silent`.  
An energy total over nodes that do not all report energy is marked `(partial)`.

## Findings

A rule is a check over 1 round of the whole cluster.
A finding is 1 thing a rule saw, printed as the sentence of the rule and a detail.
1 rule can give several findings.
[Doctor rules](../reference/doctor-rules.md) lists the 8 rules.

Nodes that hold different models are not a finding.
A request is forwarded to a node that holds its model.

## Terms

| Term | Meaning |
|---|---|
| Observer | a program outside the cluster that reads every node and compares them |
| Node id | the name a node gives itself, `[cluster] node_id` in its configuration |
| Seed | an address named with `--node` or read from `--config` |
| Discovery | listening to the announcements the nodes send on a multicast group |
| Foreign cluster | nodes announcing another cluster name on the same network |
| Round | 1 read of every node, every `--every` seconds in a view |
| Finding | 1 inconsistency a rule saw in a round |
| Catalogue | the models a node says it serves, the `serves` field of its cluster state |
| Peer view | whom a node sees, from its `/api/cluster/peers` |
| Layer time | the milliseconds a node spends issuing each layer, per token |
