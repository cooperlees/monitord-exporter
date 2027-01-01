# monitord-exporter

Tell Prometheus how happy your systemd is! 😊

A Prometheus exporter using [monitord](https://github.com/cooperlees/monitord) to export systemd health metrics — networkd interfaces, PID 1 stats, per-service stats, system state, unit counts, unit file stats, timers, D-Bus stats, boot blame, unit verification, and machine/container stats.

Stats are collected **on-demand** per Prometheus scrape (not polled on an interval), keeping resource usage minimal.

## How It Works

monitord-exporter wraps the [monitord](https://github.com/cooperlees/monitord) Rust library as a Prometheus exporter. On each scrape request, it calls `monitord::stat_collector()` which queries systemd over D-Bus in real-time, maps the results into Prometheus gauge and counter metrics, and serves them over HTTP.

The binary is optimized for small size (LTO + `opt-level = "z"`), making it suitable for embedded systems.

```
Prometheus scrape → HTTP endpoint ([::]:port) → monitord::stat_collector() → D-Bus → systemd
                                                       ↓
                                             Prometheus metrics served
```

## Requirements

- Linux with systemd
- D-Bus system bus access
- Optional: `systemd-networkd` for networkd metrics
- Optional: `systemd-analyze` for `--boot-blame`, `--verify` and `--security` (systemd v250+) features
- Root or appropriate capabilities for PID 1 procfs stats

## Install

```bash
cargo install monitord-exporter
```

Or download a binary from [GitHub Releases](https://github.com/cooperlees/monitord-exporter/releases):

- `monitord-exporter-linux-amd64` — x86_64
- `monitord-exporter-linux-aarch64` — ARM64
- `monitord-exporter-linux-amd64-musl` — x86_64, static musl build
- `monitord-exporter-linux-aarch64-musl` — ARM64, static musl build

The default (glibc) builds suit most hosts. The `-musl` ones are fully static, so they run with any
or no libc, and use less memory but more CPU per collection.

### Resource usage

The exporter runs at most 2 tokio worker threads and, with glibc, a single malloc arena, so its memory
doesn't grow with the host's CPU count. Set `TOKIO_WORKER_THREADS` or `MALLOC_ARENA_MAX` in its
environment to override either.

Two similar 32 CPU hosts (about 740 and 650 units), restarted together and scraped every 120 seconds
for 2h13m with OTLP export on:

| Build | Anonymous memory, last 20 min | RSS, last 20 min | Total CPU | Median scrape |
| --- | --- | --- | --- | --- |
| 1.5.0 | 53.6 MB, still growing | 62.7 MB | 5.5 s | 294 ms |
| 2 workers and 1 arena (default) | 7.4 MB | 16.4 MB | 5.2 s | 289 ms |

glibc against musl, both with 2 workers, on one 32 CPU host over 180 quick scrapes:

| Build | Anonymous memory | RSS | CPU per scrape | Median scrape |
| --- | --- | --- | --- | --- |
| glibc (default) | 12.2 MB | 20.3 MB | 21.1 ms | 29 ms |
| musl | 6.4 MB | 12.3 MB | 26.7 ms | 29 ms |

## Usage Examples

```bash
# Monitor ssh and docker services on port 9090
monitord-exporter -p 9090 -s ssh.service -s docker.service

# Minimal: just unit counts and system state, no networkd/pid1
monitord-exporter -p 9090 --no-networkd --no-pid1

# Full monitoring with boot blame and verification
monitord-exporter -p 9090 -s ssh.service --boot-blame --boot-blame-count 10 --verify

# How sandboxed is each service? systemd-analyze security scores
monitord-exporter -p 9090 --security

# Prefer systemd's varlink APIs, falling back to D-Bus per collector (>= 0.27.0)
monitord-exporter -p 9090 --varlink

# Prove a host is varlink-clean: no collector may fall back to D-Bus (>= 0.27.1)
monitord-exporter -p 9090 --varlink --varlink-no-fallback

# Skip systemd-report: don't collect other sources or serve io.monitord (>= 1.1.0)
monitord-exporter -p 9090 --no-report-collect --no-report-serve

# Load settings from a monitord.conf file (>= 0.19.0)
monitord-exporter -p 9090 -c /etc/monitord.conf

# Debug logging
monitord-exporter -p 9090 -l debug
```

## CLI Reference

### Config file (>= 0.19.0)

| Flag | Description |
|------|-------------|
| `-c, --config` | Path to a `monitord.conf` config file. Mutually exclusive with all other config arguments. |

When `-c` is supplied the exporter reads all monitord settings (services, timers, feature toggles, D-Bus address, etc.) from the provided INI-format config file — the same file format used by the `monitord` daemon. Passing any other config flag together with `-c` is an error. The exporter-only flags `-p/--port` and `-l/--log-level` may still be used alongside `-c`.

### Core options

| Flag | Default | Description |
|------|---------|-------------|
| `-p, --port` | `1` | TCP port to listen on (use >1024 for non-root) |
| `-d, --dbus-address` | `unix:path=/run/dbus/system_bus_socket` | D-Bus address |
| `-l, --log-level` | `Info` | Log level: error, warn, info, debug, trace |

### Feature toggles (disable collectors)

| Flag | Description |
|------|-------------|
| `--no-networkd` | Disable networkd interface stats |
| `--no-pid1` | Disable PID 1 process stats |
| `--no-system-state` | Disable system state |
| `--no-timers` | Disable timer stats |
| `--no-dbus` | Disable D-Bus stats |
| `--no-unit-states` | Disable per-unit state tracking |
| `--no-machines` | Disable machine/container stats |

### Service & timer tracking

| Flag | Description |
|------|-------------|
| `-s, --services` | Services to track (repeatable, e.g. `-s ssh.service -s docker.service`) |
| `--timers` | Specific timers to track (repeatable) |

### Boot analysis

| Flag | Default | Description |
|------|---------|-------------|
| `--boot-blame` | disabled | Enable boot blame stats (requires `systemd-analyze`) |
| `--boot-blame-count` | `5` | Number of slowest boot units to report (requires `--boot-blame`) |
| `--no-boot-cache` | cache enabled | Disable boot blame result caching (requires `--boot-blame`) |

### Other

| Flag | Default | Description |
|------|---------|-------------|
| `--verify` | disabled | Enable unit verification via `systemd-analyze verify` |
| `--security` | disabled | Export per-service exposure scores from `systemd-analyze security` (systemd v250+, >= 1.3.0). See [Security metrics](#security-metrics-monitord_security_) |
| `--security-failed-checks` | disabled | Also export every check each service fails, up to ~80 series per service (requires `--security`) |
| `--varlink` | disabled | Collect via systemd's varlink APIs where available, falling back to D-Bus per collector |
| `--varlink-no-fallback` | disabled | Forbid every varlink fallback, so a varlink failure fails that collector instead of being served over D-Bus (requires `--varlink`, >= 0.27.1) |
| `--networkd-state-file-path` | `/run/systemd/netif/links` | Path to networkd link state files |
| `--no-report-collect` | collect enabled | Don't collect metrics from other systemd-report sources in `/run/systemd/report/` (systemd v260+, >= 1.1.0). See [systemd-report integration](#systemd-report-integration) |
| `--no-report-serve` | serve enabled | Don't serve the exporter's own health to systemd-report as `io.monitord` (systemd v260+, >= 1.1.0) |

`--varlink` is the master switch only. Each varlink-capable collector also has
its own `varlink = true|false` key in the `[networkd]`, `[system-state]`,
`[units]`, `[machines]`, `[boot]` and `[verify]` sections of a `monitord.conf`
(all default `true`), so keeping a single collector on D-Bus while the rest
move to varlink requires `-c`.

`--varlink-no-fallback` (`no_fallback = true` in the `[varlink]` section of a
`monitord.conf`) removes the safety net: instead of logging a warning and
quietly serving the collector over D-Bus, a varlink failure becomes that
collector's error. The scrape itself still succeeds and the other collectors
still report. That makes it an assertion rather than a fallback, which is what
you want when validating a varlink-only host or gating CI on one. Leave it off
in production, where a silent D-Bus fallback beats a hole in the dashboard.

A failed collector contributes no *new* data that run, but "no new data" shows
up three different ways in the scrape, which matters when writing alerts:

| What | On a failed collector | Why |
|------|----------------------|-----|
| `monitord_varlink_usage{collector="..."}` | series **disappears** | the gauge is `reset()` each scrape and only re-set for collectors that recorded a transport |
| Aggregate gauges (e.g. `monitord_units_active_units`) | read **`0`** | each scrape starts from a fresh `MonitordStats::default()`, and these are set unconditionally |
| Per-entity series (`monitord_service_*`, `monitord_networkd_*`) | keep the **previous scrape's values** | these `GaugeVec`s are not reset, so the old label sets persist until a later scrape overwrites them |

So absence, `0`, and stale are three distinct PromQL situations here. The
honest liveness signal across all three is `monitord_varlink_usage` absence,
not a zero on the aggregate gauges.

Note that "varlink-clean" has a limit worth knowing: the `dbus_stats` collector
has no varlink path at all (it reports on the bus daemon itself), so it uses
the bus regardless of this flag and never reports a fallback. Machine
*enumeration* does have a varlink path (machined's `io.systemd.Machine.List`,
systemd v257+), and every per-container sub-collector (networkd, system
state, version, units) honors `no_fallback` too.

Container varlink connects from inside the container's PID namespace, so a
non-root exporter additionally needs `CAP_SYS_ADMIN` there on top of
`CAP_SYS_PTRACE`. Without it monitord warns once and collects that machine
over D-Bus instead; with `no_fallback` that downgrade is an error. The packaged
unit grants neither: see [Collecting from containers](#collecting-from-containers).

## Metrics Reference

All metrics use the `monitord_` prefix. The example output below shows a subset; see each category for the full list.

### Networkd metrics (`monitord_networkd_*`)

Per-interface gauges (labeled by `interface_name`): address_state, admin_state, carrier_state, ipv4_address_state, ipv6_address_state, oper_state, required_for_online. Plus a global `managed_interfaces` count.

### PID 1 metrics (`monitord_pid1_*`)

Process stats for PID 1 (systemd): cpu_time_kernel, cpu_user_kernel, fd_count, memory_usage_bytes, tasks.

### Service metrics (`monitord_service_*`)

Per-service gauges (labeled by `service_name`): active_enter_timestamp, active_exit_timestamp, cpuusage_nsec, inactive_exit_timestamp, ioread_bytes, ioread_operations, memory_available, memory_current, nrestarts, processes, restart_usec, state_change_timestamp, status_errno, tasks_current, timeout_clean_usec, watchdog_usec.

### System state (`monitord_system_state`)

Overall systemd system state as a numeric enum value.

### Unit counts (`monitord_units_*`)

Counts of systemd units by type: active, automount, device, failed, inactive, loaded, masked, mount, not_found, path, scope, service, slice, socket, target, timer, total. Plus `jobs_queued`.

### Unit files metrics (`monitord_unit_files_*`)

Unit file counts by scope and unit type from filesystem stats:

- `monitord_unit_files_generated{scope="root|user",unit_type="..."}`
- `monitord_unit_files_transient{scope="root|user",unit_type="..."}`

### Timer metrics (`monitord_timer_*`)

Per-timer gauges (labeled by `timer_name`): accuracy_usec, fixed_random_delay, last_trigger_usec, last_trigger_usec_monotonic, next_elapse_usec_monotonic, next_elapse_usec_realtime, persistent, randomized_delay_usec, remain_after_elapse, service_unit_last_state_change_usec, service_unit_last_state_change_usec_monotonic.

`next_elapse_usec_*` is `18446744073709551615` (systemd's "infinity") when no next run is
scheduled: the timer is stopped, has elapsed for the last time, or its service is still running. It is
`0` for a clock the timer doesn't use. Skip both when working out the time until the next run:

```promql
(monitord_timer_next_elapse_usec_realtime > 0 < 1.8e19) / 1e6 - time()
```

### Unit state metrics (`monitord_unit_*`)

Per-unit gauges (labeled by `unit_name`): active_state, load_state, unhealthy, time_in_state_usecs.

### D-Bus metrics (`monitord_dbus_*`)

System-wide D-Bus stats: serial, active_connections, incomplete_connections, bus_names, peak_bus_names, peak_bus_names_per_connection, match_rules, peak_match_rules, peak_match_rules_per_connection.

Per-UID stats (`monitord_dbus_user_*`): bytes_cur, bytes_max, fds_cur, fds_max, matches_cur, matches_max, objects_cur, objects_max.

Per-peer stats (`monitord_dbus_peer_*`): name_objects, matches, match_bytes, reply_objects, incoming_bytes, incoming_fds, outgoing_bytes, outgoing_fds.

### Collection stats (`monitord_stat_collection_run_time_ms`)

End-to-end duration of the last monitord stat collection run in milliseconds. Always exported; useful for tracking collection overhead.

### Collector timing metrics (`monitord_collector_*`, `monitord_units_collection_*`)

Per-collector wall-time breakdown of the last `stat_collector` cycle, plus the inner D-Bus phase breakdown of the units collector. Always exported.

Per-collector gauges (labeled by `collector`, e.g. `units`, `pid1`, `dbus_stats`, `boot_blame`, `verify`, `version`, `system_state`, `networkd`, `machines`):

- `monitord_collector_start_offset_ms` — ms from the top of the cycle to the collector future's first poll. Sub-ms when collectors run in parallel; a non-trivial value means the spawn loop or runtime is delaying first poll.
- `monitord_collector_elapsed_ms` — ms from first poll to completion.
- `monitord_collector_success` — `1` if the collector returned `Ok`, else `0`.

Units collector inner phases (no labels):

- `monitord_units_collection_list_units_ms` — time of the systemd `ListUnits` D-Bus call (one batched call returning all units).
- `monitord_units_collection_unit_files_ms` — time spent collecting filesystem unit file stats.
- `monitord_units_collection_per_unit_loop_ms` — time spent in the per-unit parse loop, including any per-unit D-Bus calls.
- `monitord_units_collection_timer_dbus_fetches` — count of timer D-Bus property fetches this run.
- `monitord_units_collection_state_dbus_fetches` — count of unit-state D-Bus fetches this run.
- `monitord_units_collection_service_dbus_fetches` — count of per-service D-Bus property fetches this run.

Comparing `sum(monitord_collector_elapsed_ms) / monitord_stat_collection_run_time_ms` gives an effective parallelism ratio (`≈ N` means N-way parallelism, `≈ 1` means effectively serial).

### Varlink usage metrics (`monitord_varlink_usage`)

Which transport served each collector on the last run, labeled by `collector`
(`version`, `system_state`, `units`, `networkd`, `machines`, `boot_blame`,
`verify`): `1` when the varlink attempt succeeded, `0` when the collector fell
back to D-Bus (or to file-based collection for networkd). Collectors with no
varlink path at all (`pid1`, `dbus_stats`) and disabled collectors have no
series, so the series that are present are exactly the enabled set and
`avg(monitord_varlink_usage)` is the share of collectors served by varlink.

These are always exported, not gated on `--varlink`: every enabled collector
records the transport that served it, so without the flag the series are still
present and read `0`. The flag is only what makes a `1` possible.

With `--varlink-no-fallback` a collector that cannot use varlink fails outright,
so it records no transport and drops out of this metric entirely for that run
instead of reporting a `0` - absence, not a zero, is the signal there. Note
this is specific to *this* metric; that collector's other gauges read `0` or go
stale rather than disappearing (see the table under `--varlink-no-fallback`).

Collectors flip from `0` to `1` with no config change as the host's systemd
upgrades past each endpoint's minimum version (networkd and machine
enumeration v257+, system state/version v258+, units v260+, unit details
v261+), so graphing this over a fleet shows varlink adoption climbing.

### Boot blame metrics (`monitord_boot_blame_*`)

Enabled with `--boot-blame`. Reports the N slowest units at boot: `activation_time_seconds` (labeled by `unit_name`).

### Verify metrics (`monitord_verify_*`)

Enabled with `--verify`. Reports unit verification failures:

- **failed_units_total**: how many units fail
- **failed_units_by_type**: the same, labeled by `unit_type`
- **failed_unit_problems**: how many problems each failing unit has, labeled by `unit_name`
  (>= 1.5.0). Only failing units have a series, and it goes away once the unit is fixed. A
  problem in a template's file counts once, under the template's name (`foo@.service`).

To see what the problems are, run `systemd-analyze verify <unit>` on the host.

Only loaded units with a unit file are checked, so not generated or transient ones. If
`systemd-analyze verify` can't check them there are no `monitord_verify_*` series, and
`monitord_collector_success{collector="verify"}` is 0. Alert on that too.

Units whose binary the exporter's user can't look up, such as in `/root`, don't count as failures.

monitord caches the result until systemd reloads its units, for 10 minutes at most by default. A unit
file or binary changed without a `daemon-reload` can take that long to be noticed. The cache age
(`cache_max_age_secs`, 0 turns it off), `cache_dir` and the unit allowlist and blocklist can only be
set in the `[verify]` section of a `monitord.conf`.

### Security metrics (`monitord_security_*`)

Enabled with `--security`, or `[security] enabled = true` with `-c`. Reports what
`systemd-analyze security` thinks of every loaded long-running service on the host:

- **exposure**: 0.0 (best) to 10.0 (worst), labeled by `service_name`
- **predicate**: systemd's rating of it, labeled by `service_name`. 0 = unknown, 1 = PERFECT,
  2 = SAFE, 3 = OK, 4 = MEDIUM, 5 = EXPOSED, 6 = UNSAFE, 7 = DANGEROUS
- **failed_check_exposure**: what each failed check adds to the exposure, labeled by
  `service_name` and `check`. Only with `--security-failed-checks` (`failed_checks = true` on
  top of `enabled = true`), as it is up to ~80 series per service
- **analyzer_info**: always 1, with the version of `systemd-analyze` in `version`. Its checks
  change between releases, so compare scores from the same version

The label is `service_name`, as in `monitord_service_*`. The unit state and boot blame metrics
call it `unit_name`.

monitord caches the scores until systemd reloads its units, for an hour at most by default.
The cache age (`cache_max_age_secs`), `cache_dir` and the service allowlist and blocklist can
only be set in a `monitord.conf`. The shipped unit can only write to `/run/monitord`, so with
another `cache_dir` the scores are only cached in memory.

If there are no `monitord_security_*` series at all, check
`monitord_collector_success{collector="security"}`: it is 0 if `systemd-analyze` is missing or
too old. See
[Security exposure scores](https://github.com/cooperlees/monitord#security-exposure-scores)
in the monitord README for what a score does not tell you.

### Exporter resource usage (`monitord_self_*`)

What the exporter process itself uses (>= 1.5.0). Always on from the CLI; with `-c` it
follows `[self] enabled`, which is off by default.

- **cpu_seconds_total**: labeled by `mode`: `user`, `system`, or `children` for finished child
  processes, which is mostly `systemd-analyze` run for `--verify` and `--security`
- **cpu_throttled_seconds_total**: time held back by the unit's CPU quota
- **memory_rss_bytes**, **memory_peak_bytes** and **memory_anon_bytes**: resident memory, its
  highest value so far, and the part not backed by files, where a leak shows
- **fd_count** and **fd_limit**: open file descriptors and the soft limit on them
- **threads**
- **major_faults_total**: page faults that had to wait for a disk read
- **io_read_bytes_total** and **io_write_bytes_total**: storage IO, children included
- **pressure_seconds_total**: time some task waited for a `resource`: `cpu`, `memory` or `io`
  (PSI)

Throttling and pressure are those of the exporter's cgroup, the rest of its process. A metric
the kernel has no data for has no series.

### systemd version (`monitord_systemd_version_*`)

Reports the running systemd version: `major` (numeric) and `info` (labeled with version string).

### Machine/container metrics (`monitord_machine_*`)

Mirrors host metrics per machine/container, labeled by `machine_name`:

- **system_state** — systemd system state (numeric)
- **units** — unit counts by type (activating, active, failed, etc.)
- **pid1** — PID 1 CPU, memory, FDs, tasks
- **service** — per-service stats (labeled by `machine_name` + `service_name`)
- **networkd** — managed interface count
- **timer** — per-timer stats (labeled by `machine_name` + `timer_name`; gated by `--no-timers`)
- **unit_state** — per-unit active/load state (labeled by `machine_name` + `unit_name`; gated by `--no-unit-states`)
- **unit_files** — generated/transient unit file counts (labeled by `machine_name` + `scope` + `unit_type`)
- **version** — systemd version inside the machine (`major` numeric, `info` labeled with version string)
- **boot_blame** — slowest boot units (gated by `--boot-blame`)
- **verify** — unit verification failures, with `failed_unit_problems` also labeled by `unit_name` (gated by `--verify`)
- **units_collection** — per-machine units collector inner timings (`monitord_machine_units_collection_{list_units_ms,unit_files_ms,per_unit_loop_ms,timer_dbus_fetches,state_dbus_fetches,service_dbus_fetches}`)
- **varlink_usage** — transport that served each collector inside the machine (`monitord_machine_varlink_usage`, labeled by `machine_name` + `collector`). The host-side `machines` series covers enumeration only (`io.systemd.Machine.List` on systemd v257+, machined's D-Bus API before that). Container collection over varlink needs `CAP_SYS_ADMIN` (to enter the container's PID namespace) on top of `CAP_SYS_PTRACE`; without it monitord warns once and falls back to D-Bus for machines.

### systemd-report source metrics (`monitord_report_*`)

On by default from the CLI (`--no-report-collect` turns it off); with `-c` it
follows `[report] collect`. Per source (labeled by `source`, the socket name
such as `io.systemd.Basic`): `source_up`, `source_dropped_metrics` and
`source_colliding_metrics`. Every numeric value a source publishes is
`monitord_report_metric`, labeled by `source` and `metric` (monitord's flat
key: the metric name without the source prefix, then `.<object>` and
`.<field>_<value>` parts). Booleans are 0/1. String values (versions, names)
are `monitord_report_info{source, metric, value} 1`, one series per string, so
the numeric gauge keeps one series per metric. Both are reset each scrape, so
vanished sources, metrics and old string values drop out. The CLI blocklist
keeps the high-cardinality strings (host IDs, journal entries) out; with `-c`,
`[report.metrics.blocklist]` is yours to set.

## systemd-report integration

systemd 260+ ships `systemd-report`, which reads metrics from every
`io.systemd.Metrics` varlink socket in `/run/systemd/report/`. The exporter
takes part in two ways, both on by default from the CLI and both harmless on
older systemd (no sources are found, and serving logs one warning):

- **Collect** (`--no-report-collect` to disable, `[report] collect` with `-c`):
  every other source in `/run/systemd/report/` is read on each scrape and
  exported as `monitord_report_*`. `io.systemd.Manager` and
  `io.systemd.Network` are skipped (the units and networkd collectors already
  cover them), as are `io.systemd.CGroup` and `io.monitord`. From the CLI,
  host and hardware identifiers and journal entries
  (`io.systemd.Basic.{BootID,Hostname,MachineID,SMBIOS,TPM2}` and
  `io.systemd.Journal.HighPriorityMessage`) are never collected; with `-c` use
  `[report.metrics.blocklist]`, as in monitord's example config.
- **Serve** (`--no-report-serve` to disable, `[report] enabled` with `-c`):
  the exporter's own health (last run healthy, run and failure counters,
  per-collector timings) is served as the `io.monitord` source, the same
  metrics the monitord daemon serves.

  **Freshness:** `io.monitord` only refreshes when Prometheus scrapes, unlike
  the monitord daemon, which refreshes every `daemon_stats_refresh_secs`. On a
  long scrape interval (or if scraping stops), systemd-report readers see the
  last scrape's health. Check `io.monitord.lastCollectionTimestamp` to judge
  how old it is, scrape at least every 60s, and have alerts on
  `io.monitord.healthy` also fire when that timestamp is stale. On-demand
  refresh is tracked in
  [#91](https://github.com/cooperlees/monitord-exporter/issues/91).

Serving needs the socket `/run/systemd/report/io.monitord`. The packaged
service runs unprivileged and can't create it, so install
[monitord-exporter-report.socket](monitord-exporter-report.socket) and let
systemd pass it in:

```bash
systemctl enable --now monitord-exporter-report.socket
systemctl restart monitord-exporter.service
systemd-report metrics io.monitord
```

Run as root, the exporter binds the socket itself instead. It is the same
path monitord's `monitord-report.socket` uses, so only one of monitord or the
exporter can serve it on a host: whichever starts second logs a warning and
keeps collecting.

## Security hardening

The packaged [monitord-exporter.service](monitord-exporter.service) is sandboxed.
`systemd-analyze security monitord-exporter.service` scores it **1.7 (OK)**, down
from 9.6 for the unit before hardening (lower is better). It needs no newer systemd than
before: every option is known to systemd 255.

The unit runs as a `monitord` user, which has to exist or the service won't start:

```bash
useradd --system --no-create-home monitord
```

### What is enabled

| Option | What it does | Why it is safe here |
|--------|--------------|---------------------|
| `User=monitord` | Runs as its own unprivileged user. | Replaces `User=nobody`, which systemd warns "is not safe" because unrelated services share it. |
| `CapabilityBoundingSet=CAP_NET_BIND_SERVICE` | No process in the service can ever hold another capability. | Only needed to bind the default port 1. With `-p` above 1024 you can empty this and `AmbientCapabilities=`. |
| `NoNewPrivileges=yes` | setuid/setgid binaries and file capabilities give nothing. | The only things executed are `systemd-analyze` and, with OTLP, `dbus-daemon --version`. |
| `RestrictSUIDSGID=yes` | Can't create setuid/setgid files. | Never does. |
| `ProtectSystem=strict` | The whole filesystem is read-only except `/dev`, `/proc`, `/sys` and `RuntimeDirectory=`. | Only the boot blame, verify and security score caches are written, to `/run/monitord`. |
| `ProtectHome=read-only` | `/home`, `/root` and `/run/user` are read-only. | `yes` would hide binaries that units run from `/home`, so `--verify` could not check them. |
| `PrivateTmp=yes` | Own `/tmp` and `/var/tmp`. | **Required** with `ProtectSystem=strict` for `--verify`: without a writable temp dir `systemd-analyze` exits before checking anything. |
| `PrivateDevices=yes` | Only pseudo devices such as `/dev/null`. | No device access needed. |
| `UMask=0077` | New files are private to the service. | Only it reads the cache. |
| `ProtectClock=yes` | Can't set the clock. | Only reads it. |
| `ProtectControlGroups=yes` | `/sys/fs/cgroup` is read-only. | Service stats only read it. |
| `ProtectHostname=yes` | Can't change the hostname. | Never does. |
| `ProtectKernelLogs=yes`, `ProtectKernelModules=yes`, `ProtectKernelTunables=yes` | No kernel log or module loading; `/proc/sys` and `/sys` are read-only. | Only reads `boot_id`, `meminfo` and interface indexes. |
| `LockPersonality=yes`, `RestrictRealtime=yes`, `PrivateIPC=yes`, `RemoveIPC=yes` | No execution domain changes, realtime scheduling or shared SysV IPC. | None are used. |
| `MemoryDenyWriteExecute=yes` | No memory that is both writable and executable. | No JIT. |
| `RestrictNamespaces=yes` | Can't create or join namespaces. | Only container collection over varlink does (see below). |
| `RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6` | No netlink, raw packet or exotic sockets. | D-Bus and varlink use `AF_UNIX`; metrics and OTLP use IP. |
| `SystemCallArchitectures=native` | No 32-bit syscalls. | Everything run is native. |
| `SystemCallFilter=@system-service`, minus `@privileged @resources` | Syscall allowlist for normal services. `SystemCallErrorNumber=EPERM` returns an error instead of killing the process. | No blocked call is needed for host collection. |

### What is left out, and why

| Option | Result when tested |
|--------|--------------------|
| `ProtectProc=noaccess`, `invisible` or `ptraceable` | Breaks: `/proc/1` can't be read, so all `monitord_pid1_*` metrics vanish. `invisible` is fine with `--no-pid1`. |
| `PrivatePIDs=yes` | Breaks silently: PID 1 becomes the exporter, so `monitord_pid1_*` describes the wrong process. |
| `ProcSubset=pid` | Hides `boot_id`, so the boot blame cache never works and that collector takes ~80ms instead of under 1ms per scrape. The verify and security caches are then only kept in memory. |
| `ProtectHome=tmpfs`, `TemporaryFileSystem=/home`, `NoExecPaths=/` | Causes false `--verify` failures for units with binaries in `/home` or (`NoExecPaths=`) outside `/usr`. |
| `PrivateUsers=yes` | Can't bind ports up to 1024. Works with a higher `-p`. |
| `PrivateNetwork=yes`, `RestrictAddressFamilies=` without `AF_UNIX` or IP | Breaks: Prometheus can't connect, or D-Bus and varlink can't be reached. |
| `DynamicUser=yes` | Works with dbus-broker. With `dbus-daemon`, which can't look up dynamic users, every D-Bus collector fails unless the host already has a `monitord` user. |
| `RestrictFileSystems=` | The service failed to start (`Failed to create inner BPF map`) on systemd 261 with Linux 7.3. |
| `RootDirectory=`, `RootImage=` | Not tested. The exporter has to see the host's units, sockets and cgroups. |
| `MemoryMax=`, `TasksMax=` | 128M and 64 tasks worked on the test host, but the right values depend on its CPU and unit counts. |

### Optional: restrict the network

These depend on your site, so they aren't in the unit. Allow your Prometheus
servers (and OTLP collector, if used), and match the port to `-p`:

```ini
# /etc/systemd/system/monitord-exporter.service.d/network.conf
[Service]
IPAddressDeny=any
IPAddressAllow=localhost 2001:db8::/64
SocketBindDeny=any
SocketBindAllow=ipv6:tcp:1
```

### Collecting from containers

The packaged unit collects host stats only, as it did before hardening. It still
lists machines and tries to connect to any containers, which logs a
`Permission denied` warning for each one: turn that off with `--no-machines`, or
`enabled = false` under `[machines]` with `-c`.

Reading containers takes broad capabilities (`CAP_SYS_PTRACE` can read other
processes' memory, `CAP_SYS_ADMIN` is close to root), so add them only where you
need them. Over D-Bus, which reaches the
container through `/proc/<leader>/root` (scores 2.0):

```ini
# /etc/systemd/system/monitord-exporter.service.d/machines.conf
[Service]
AmbientCapabilities=CAP_SYS_PTRACE
CapabilityBoundingSet=CAP_SYS_PTRACE
```

Over varlink (scores 2.4). A small helper joins the container's PID namespace and
then drops all its capabilities, hence the namespace and `capset` exceptions:

```ini
# /etc/systemd/system/monitord-exporter.service.d/machines.conf
[Service]
AmbientCapabilities=CAP_SYS_PTRACE CAP_SYS_ADMIN
CapabilityBoundingSet=CAP_SYS_PTRACE CAP_SYS_ADMIN
RestrictNamespaces=
RestrictNamespaces=pid
SystemCallFilter=capset
```

### Upgrading from the `nobody` unit

- The service now runs as `monitord`, not `nobody`: create that user first. If a D-Bus policy lets
  `nobody` read `org.freedesktop.DBus.Debug.Stats`, change it to `monitord`.
- An existing boot blame cache in `/run/monitord` is kept.
- Drop-ins that set `User=`, `Group=` or `ExecStart=` keep working.

## Prometheus Scrape Config

```yaml
scrape_configs:
  - job_name: 'monitord'
    static_configs:
      - targets: ['localhost:9090']
```

## Example Output

The following shows a subset of metrics from a typical scrape. See the [Metrics Reference](#metrics-reference) for the full list.

```console
# HELP monitord_networkd_address_state Protocol independent address states
# TYPE monitord_networkd_address_state gauge
monitord_networkd_address_state{interface_name="eth0"} 3
monitord_networkd_address_state{interface_name="wg0"} 3
# HELP monitord_networkd_admin_state Is the interface configured to be operational
# TYPE monitord_networkd_admin_state gauge
monitord_networkd_admin_state{interface_name="eth0"} 4
monitord_networkd_admin_state{interface_name="wg0"} 4
# HELP monitord_networkd_carrier_state Does the link have physical signal or not
# TYPE monitord_networkd_carrier_state gauge
monitord_networkd_carrier_state{interface_name="eth0"} 5
monitord_networkd_carrier_state{interface_name="wg0"} 5
# HELP monitord_networkd_managed_interfaces Count of interfaces networkd manages
# TYPE monitord_networkd_managed_interfaces gauge
monitord_networkd_managed_interfaces 2
# HELP monitord_networkd_oper_state Interface overall operational state
# TYPE monitord_networkd_oper_state gauge
monitord_networkd_oper_state{interface_name="eth0"} 9
monitord_networkd_oper_state{interface_name="wg0"} 9
# HELP monitord_pid1_cpu_time_kernel CPU time used by PID1
# TYPE monitord_pid1_cpu_time_kernel gauge
monitord_pid1_cpu_time_kernel 189
# HELP monitord_pid1_fd_count Open file descriptors for PID1
# TYPE monitord_pid1_fd_count gauge
monitord_pid1_fd_count 169
# HELP monitord_pid1_memory_usage_bytes Memory usage in bytes for PID1
# TYPE monitord_pid1_memory_usage_bytes gauge
monitord_pid1_memory_usage_bytes 10289152
# HELP monitord_pid1_tasks Processes / threads of PID1
# TYPE monitord_pid1_tasks gauge
monitord_pid1_tasks 1
# HELP monitord_service_active_enter_timestamp Active enter timestamp
# TYPE monitord_service_active_enter_timestamp gauge
monitord_service_active_enter_timestamp{service_name="ssh.service"} 1717037801690678
# HELP monitord_service_cpuuage_nsec CPU usage nano seconds
# TYPE monitord_service_cpuuage_nsec gauge
monitord_service_cpuuage_nsec{service_name="ssh.service"} 3257412922000
# HELP monitord_service_memory_current Memory currently in use
# TYPE monitord_service_memory_current gauge
monitord_service_memory_current{service_name="ssh.service"} 6971392
# HELP monitord_service_nrestarts Count of automatic restarts of the service
# TYPE monitord_service_nrestarts gauge
monitord_service_nrestarts{service_name="ssh.service"} 0
# HELP monitord_service_processes Count of processes
# TYPE monitord_service_processes gauge
monitord_service_processes{service_name="ssh.service"} 1
# HELP monitord_system_state systemd system state - Refer to monitord enum for meaning
# TYPE monitord_system_state gauge
monitord_system_state 3
# HELP monitord_units_active_units Count of all active units
# TYPE monitord_units_active_units gauge
monitord_units_active_units 306
# HELP monitord_units_failed_units Count of failed units
# TYPE monitord_units_failed_units gauge
monitord_units_failed_units 0
# HELP monitord_units_loaded_units Count of loaded units
# TYPE monitord_units_loaded_units gauge
monitord_units_loaded_units 431
# HELP monitord_units_total_units Count of total systemd units
# TYPE monitord_units_total_units gauge
monitord_units_total_units 475
```

### Varlink usage metrics

Always exported; the sample below is from a host run with `--varlink`. Without
that flag the same series are present and every value is `0`.

```console
# HELP monitord_varlink_usage 1 if varlink served this collector on the last run, 0 if it fell back to D-Bus (or files for networkd). Collectors with no varlink path (pid1, dbus) and disabled collectors have no series
# TYPE monitord_varlink_usage gauge
monitord_varlink_usage{collector="machines"} 0
monitord_varlink_usage{collector="networkd"} 1
monitord_varlink_usage{collector="system_state"} 1
monitord_varlink_usage{collector="units"} 0
monitord_varlink_usage{collector="version"} 1
```

### systemd-report source metrics

Present when the host has systemd-report sources besides `io.systemd.Manager`
and `io.systemd.Network` (e.g. `systemd-report-basic.socket` enabled):

```console
# HELP monitord_report_metric Numeric value passed through from a systemd-report source. metric is monitord's flat key: the metric name without the source prefix, then .<object> and .<field>_<value> parts. Booleans are 0/1; strings are in monitord_report_info
# TYPE monitord_report_metric gauge
monitord_report_metric{metric="CPUUsage.type_system",source="io.systemd.Basic"} 177191060000000
monitord_report_metric{metric="CPUUsage.type_user",source="io.systemd.Basic"} 360232390000000
monitord_report_metric{metric="DiskReadBytes./dev/sda",source="io.systemd.Basic"} 176618894336
# HELP monitord_report_info Always 1. A string value passed through from a systemd-report source, in the value label; metric is keyed as in monitord_report_metric
# TYPE monitord_report_info gauge
monitord_report_info{metric="KernelVersion",source="io.systemd.Basic",value="6.12.4-200.fc41.x86_64"} 1
# HELP monitord_report_source_up 1 if the systemd-report source answered io.systemd.Metrics.List on the last run
# TYPE monitord_report_source_up gauge
monitord_report_source_up{source="io.systemd.Basic"} 1
```

### Boot blame metrics (enabled with `--boot-blame`)

```console
# HELP monitord_boot_blame_activation_time_seconds Boot blame activation time in seconds per unit
# TYPE monitord_boot_blame_activation_time_seconds gauge
monitord_boot_blame_activation_time_seconds{unit_name="NetworkManager-wait-online.service"} 8.342
monitord_boot_blame_activation_time_seconds{unit_name="systemd-journal-flush.service"} 3.105
```

### Verify metrics (enabled with `--verify`)

```console
# HELP monitord_verify_failed_unit_problems Problems systemd-analyze verify found in each failing unit. Units without any have no series
# TYPE monitord_verify_failed_unit_problems gauge
monitord_verify_failed_unit_problems{unit_name="backup.timer"} 1
monitord_verify_failed_unit_problems{unit_name="foo.service"} 2
# HELP monitord_verify_failed_units_by_type Count of units with verification failures by unit type
# TYPE monitord_verify_failed_units_by_type gauge
monitord_verify_failed_units_by_type{unit_type="service"} 1
monitord_verify_failed_units_by_type{unit_type="timer"} 1
# HELP monitord_verify_failed_units_total Total count of units with verification failures
# TYPE monitord_verify_failed_units_total gauge
monitord_verify_failed_units_total 2
```

### Security metrics (enabled with `--security --security-failed-checks`)

One service, trimmed to 3 of its 27 failed checks:

```console
# HELP monitord_security_analyzer_info Always 1. Version of the systemd-analyze that did the scoring; checks differ between versions
# TYPE monitord_security_analyzer_info gauge
monitord_security_analyzer_info{version="261.3-0ubuntu3"} 1
# HELP monitord_security_exposure systemd-analyze security exposure of the service, from 0.0 (best) to 10.0 (worst)
# TYPE monitord_security_exposure gauge
monitord_security_exposure{service_name="chrony.service"} 3.7
# HELP monitord_security_failed_check_exposure What a failed systemd-analyze security check adds to the exposure of the service. Passed checks have no series
# TYPE monitord_security_failed_check_exposure gauge
monitord_security_failed_check_exposure{check="NoNewPrivileges",service_name="chrony.service"} 0.2
monitord_security_failed_check_exposure{check="PrivateDevices",service_name="chrony.service"} 0.2
monitord_security_failed_check_exposure{check="PrivateNetwork",service_name="chrony.service"} 0.5
# HELP monitord_security_predicate systemd's rating of the exposure: 0 = unknown, 1 = PERFECT, 2 = SAFE, 3 = OK, 4 = MEDIUM, 5 = EXPOSED, 6 = UNSAFE, 7 = DANGEROUS
# TYPE monitord_security_predicate gauge
monitord_security_predicate{service_name="chrony.service"} 3
```

## Development

To do test runs (requires `systemd` and optionally `systemd-networkd` _installed_):

```bash
cargo run -- -p 1234 -l debug         # Run locally with debug logging
cargo build --release --all-features   # Release build (optimized for size via LTO)
```

- Use `-p` > 1024 to run as non-root / without capabilities
- Root is required to read procfs stats of PID 1
- The exporter binds to `[::]` (IPv6)

Ensure the following pass before submitting a PR (CI checks):

- `cargo test`
- `cargo clippy`
- `cargo fmt`
