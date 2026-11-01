# Commands

## Synopsis

```
lokpit [--node URL]... [--config PATH] [--no-discovery] [watch [--every SECONDS]]
lokpit [--node URL]... [--config PATH] [--no-discovery] doctor
lokpit [--node URL]... [--config PATH] [--no-discovery] export [--listen ADDR]
lokpit-gui [--node URL]... [--config PATH] [--no-discovery] [--every SECONDS]
```

`lokpit` with no command runs `watch`.
The options of `lokpit` go before the command, and the options of a command after it.

## The commands

| Command | What it does |
|---|---|
| `lokpit watch` | Opens the terminal view and polls the cluster every `--every` seconds until `q` or `Esc`. |
| `lokpit doctor` | Listens once, runs 1 round, prints 1 line per finding and exits with their count. |
| `lokpit export` | Listens once, runs 1 round and prints the cluster as OpenMetrics text on standard output. |
| `lokpit-gui` | Opens the window and polls the cluster every `--every` seconds until the window closes. |

## Options

<!-- site: widget table id=lokpit-commands-options -->
| Option | Taken by | Default | Effect |
|---|---|---|---|
| `--node URL` | `lokpit`, `lokpit-gui` | none | Polls the node at `URL`. Repeat it for several nodes. |
| `--config PATH` | `lokpit`, `lokpit-gui` | none | Reads the `[cluster]` block of a TOML file: the cluster name and the addresses of `advertise` and `join`. |
| `--no-discovery` | `lokpit`, `lokpit-gui` | off | Does not listen for announcements. |
| `--every SECONDS` | `lokpit watch`, `lokpit-gui` | `5` | Sets the time between rounds. A value under 1 counts as 1. |
| `--listen ADDR` | `lokpit export` | `127.0.0.1:9800` | Accepted and unused. `export` prints to standard output. |
| `--help`, `-h` | every command | | Prints the help. |
| `--version`, `-V` | `lokpit`, `lokpit-gui` | | Prints the name and the version. |
<!-- site: end -->

## Addresses

An address without a scheme gets `http://`.
A trailing `/` is dropped.  
The addresses of `--node` and of `--config` are merged, sorted and counted once.  
The views add the nodes heard announcing and drop them once they stop announcing and stop answering.
`doctor` and `export` add the nodes heard while they listen once.

## Configuration file

`--config` reads the configuration file of a loken node as it is.
lokpit reads 3 keys of its `[cluster]` table and ignores the rest of the file.

| Key | lokpit uses it as |
|---|---|
| `name` | the cluster name: the label `cluster` of the metrics, the title of the views, and the name that tells a foreign cluster |
| `advertise` | an address to poll |
| `join` | a list of addresses to poll |

```toml
[cluster]
name = "home"
advertise = "http://192.0.2.10:11435"
join = ["http://192.0.2.11:11435"]
```

A file without `[cluster]` gives no cluster name and no address.

## Exit status

| Status | Command | Meaning |
|---|---|---|
| `0` | every command | success, and no finding for `doctor` |
| `1` | `lokpit-gui` | the window could not open |
| `1` to `255` | `doctor` | the count of findings, 255 for 255 or more |
| `2` | every command | no node to poll, a `--config` file that cannot be read or parsed, or an option that is not valid |
| `74` | `watch` | the terminal could not be set up or drawn |

## Messages

<!-- site: widget table id=lokpit-commands-messages -->
| Message on standard error | Command | Cause |
|---|---|---|
| `no nodes: pass --node URL, or --config with a [cluster] block` | `doctor`, `export` | No address was given and none was heard. |
| `no nodes: pass --node URL, --config with a [cluster] block, or drop --no-discovery` | `watch`, `lokpit-gui` | No address was given and `--no-discovery` is set. |
| `no multicast listening (...); seeds only` | `doctor`, `export` | The discovery group cannot be joined on this machine. The command polls the addresses it was given. |
| `No such file or directory (os error 2)` | every command | The `--config` file does not exist. |
| `TOML parse error at line ...` | every command | The `--config` file is not valid TOML. |
| `unexpected argument '--node' found` | `lokpit` | An option of `lokpit` was placed after the command. |
<!-- site: end -->
