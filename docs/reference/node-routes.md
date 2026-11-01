# Node routes

lokpit reads a loken node over HTTP and hears it over multicast.

## Routes read in a round

lokpit polls the nodes one after the other, and the routes of a node one after the other.
Each request times out after 2 seconds.
A node that gives no version on `/health` is asked nothing else in that round.

<!-- site: widget table id=lokpit-node-routes-read -->
| Route | What lokpit reads | Counted for health |
|---|---|---|
| `GET /health` | the version and the uptime. The time of this request is the round trip | yes |
| `GET /api/cluster/state` | the node id, the load, the generations in flight, the lanes, the catalogue `serves` and the measured rates | yes |
| `GET /api/cluster/peers` | the nodes this node sees | no |
| `GET /api/distributed/devices` | the devices, their memory and readings, and the energy total | yes |
| `GET /api/layer_perf` | whether layer time is on, and the time of each layer | no |
| `GET /api/models/loaded` | the resident models, their status and the layers on each device | no |
| `GET /api/inflight` | the requests in flight, with their model and state | no |
<!-- site: end -->

A route that is not counted for health may fail on an older build without marking the node `degraded`.

## Route written

| Route | When |
|---|---|
| `GET /api/layer_perf?enable=1` | Layer time is switched on in a view, and on every node that joins while it is on. |
| `GET /api/layer_perf?enable=0` | Layer time is switched off, or the view that switched it on closes. |

## Routes never asked

| Route | Why lokpit leaves it alone |
|---|---|
| `/api/stage_perf` | It is a switch for the whole node and resets its counters. |
| `/api/distributed/stats` | Each call builds and starts a fresh engine. |
| `/api/distributed/recommend` | Each call builds and starts a fresh engine. |

## Discovery

lokpit joins the multicast group `239.255.42.99` on UDP port `41999` and only receives.
It never sends an announcement.

A loken node announces its cluster name, its id and its address.
lokpit keeps the announcements of its own cluster as addresses to poll, and those of another name as foreign clusters.
`--no-discovery` turns the listener off.

On a machine that runs a node, lokpit shares the port with it.
A system that refuses the shared port gives `no multicast listening (...)`, and lokpit polls the addresses it was given.

`doctor` and `export` listen for 1.2 seconds before their round.
The views listen for as long as they run.
