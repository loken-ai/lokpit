# Roadmap

The next work. [`CHANGELOG.md`](CHANGELOG.md) lists what shipped.

A row stays until its `Done when` is true.

| State | Meaning |
|---|---|
| Started | Work is under way |
| Partial | Part shipped, the rest is open |
| Planned | Not started |

| Feature | Category | Done when | State |
|---|---|---|---|
| Doctor rules for a node without a cluster | Doctor | A node that answers `clustered: false` fires `not-clustered` and not `no-peer-view`. A node without the peers route fires `no-peer-view`. | Planned |
