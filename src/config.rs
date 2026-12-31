use std::path::Path;
use std::path::PathBuf;

use anyhow::Result;
use configparser::ini::Ini;

/// Report metrics left out by default when collecting systemd-report sources
/// from the CLI: host and hardware identifiers and journal entries, which say
/// nothing about health but would land in every scrape (and, for the journal,
/// put log text in label values). The same list monitord's example
/// monitord.conf ships; see "Default metric denylist" in monitord's README.
pub const DEFAULT_REPORT_METRIC_BLOCKLIST: &[&str] = &[
    "io.systemd.Basic.BootID",
    "io.systemd.Basic.Hostname",
    "io.systemd.Basic.MachineID",
    "io.systemd.Basic.SMBIOS",
    "io.systemd.Basic.TPM2",
    "io.systemd.Journal.HighPriorityMessage",
];

/// Load a `monitord::config::Config` from an INI-format `monitord.conf` file.
///
/// `[monitord] daemon` is always forced off: the exporter runs one collection
/// per scrape, and daemon mode would make `stat_collector` loop forever (and
/// start a second systemd-report server).
pub fn load_from_file(path: &Path) -> Result<monitord::config::Config> {
    let mut ini = Ini::new();
    ini.load(path)
        .map_err(|e| anyhow::anyhow!("Failed to load config file {:?}: {}", path, e))?;
    // monitord warns that `[report] enabled = true` does nothing without
    // daemon mode. The exporter serves io.monitord itself, so claim daemon mode
    // while parsing to skip that false warning, then turn it back off below.
    if let Ok(Some(true)) = ini.getbool("report", "enabled") {
        ini.set("monitord", "daemon", Some("true".to_string()));
    }
    let mut config = monitord::config::Config::try_from(ini)
        .map_err(|e| anyhow::anyhow!("Failed to parse config file {:?}: {}", path, e))?;
    config.monitord.daemon = false;
    Ok(config)
}

/// Build a `monitord::config::Config` from the individual CLI arguments (no config file).
#[allow(clippy::too_many_arguments)]
pub fn build_from_cli(
    dbus_address: &str,
    no_networkd: bool,
    networkd_state_file_path: &Path,
    no_pid1: bool,
    no_system_state: bool,
    services: &[String],
    no_timers: bool,
    timers: &[String],
    no_dbus: bool,
    no_unit_states: bool,
    no_machines: bool,
    boot_blame: bool,
    boot_blame_count: u64,
    no_boot_cache: bool,
    verify: bool,
    security: bool,
    security_failed_checks: bool,
    per_unit_concurrency: u64,
    varlink: bool,
    varlink_no_fallback: bool,
    no_report_collect: bool,
    no_report_serve: bool,
) -> monitord::config::Config {
    let mut config = monitord::config::Config::default();
    config.monitord.dbus_address = dbus_address.to_string();
    config.networkd.enabled = !no_networkd;
    config.networkd.link_state_dir = PathBuf::from(networkd_state_file_path);
    config.pid1.enabled = !no_pid1;
    config.system_state.enabled = !no_system_state;
    config.services.extend(services.iter().cloned());
    config.timers.enabled = !no_timers;
    config.timers.allowlist.extend(timers.iter().cloned());
    config.dbus_stats.enabled = !no_dbus;
    config.units.state_stats = !no_unit_states;
    config.machines.enabled = !no_machines;
    config.boot_blame.enabled = boot_blame;
    config.boot_blame.num_slowest_units = boot_blame_count;
    config.boot_blame.cache_enabled = !no_boot_cache;
    // For both of these the cache age and the allow and blocklists are config file only knobs
    config.verify.enabled = verify;
    config.security.enabled = security;
    config.security.failed_checks = security_failed_checks;
    config.units.per_unit_concurrency = per_unit_concurrency;
    // The per-collector `varlink` toggles default to true, so this master
    // switch is all the CLI needs; opting a single collector back onto D-Bus
    // is a config file only knob.
    config.varlink.enabled = varlink;
    // Only meaningful with the master switch on - monitord warns if it is not,
    // and clap's `requires = "varlink"` keeps the CLI from getting there.
    config.varlink.no_fallback = varlink_no_fallback;
    // systemd-report (systemd v260+). Both are on by default for the exporter:
    // on older systemd /run/systemd/report is missing, so collecting finds no
    // sources and serving logs one warning; neither fails a scrape.
    config.report.collect = !no_report_collect;
    // monitord's metric blocklist is matched lowercased (the INI parser
    // lowercases keys), so store it that way.
    config.report.metric_blocklist = DEFAULT_REPORT_METRIC_BLOCKLIST
        .iter()
        .map(|m| m.to_lowercase())
        .collect();
    config.report.enabled = !no_report_serve;
    // Always on, like the collection timings: it costs about 1ms per scrape
    config.self_stats.enabled = true;
    config
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::io::Write;

    use tempfile::NamedTempFile;

    use super::*;

    // Full monitord.conf covering every option that monitord-exporter cares about.
    const FULL_CONFIG: &str = r###"
[monitord]
dbus_address = unix:path=/run/dbus/system_bus_socket
dbus_timeout = 5
daemon = false
daemon_stats_refresh_secs = 60
key_prefix = myprefix
output_format = json

[networkd]
enabled = true
link_state_dir = /run/systemd/netif/links

[pid1]
enabled = true

[services]
ssh.service
docker.service

[system-state]
enabled = true

[timers]
enabled = true

[timers.allowlist]
logrotate.timer

[timers.blocklist]
apt-daily.timer

[units]
enabled = true
varlink = false
state_stats = true
state_stats_time_in_state = true
per_unit_concurrency = 16

[units.state_stats.allowlist]
ssh.service

[units.state_stats.blocklist]
snapd.service

[machines]
enabled = false

[dbus]
enabled = true
user_stats = true
peer_stats = false
peer_well_known_names_only = false
cgroup_stats = false

[boot]
enabled = true
num_slowest_units = 10

[boot.allowlist]
network-wait-online.service

[verify]
enabled = true
cache_max_age_secs = 300
cache_dir = /tmp/monitord-test

[security]
enabled = true
failed_checks = true
cache_max_age_secs = 600
cache_dir = /tmp/monitord-test

[security.allowlist]
ssh.service

[security.blocklist]
noisy.service

[varlink]
enabled = true
no_fallback = true
"###;

    const MINIMAL_CONFIG: &str = r###"
[monitord]
output_format = json
"###;

    fn write_tmp_config(content: &str) -> NamedTempFile {
        let mut f = NamedTempFile::new().expect("Unable to create temp file");
        f.write_all(content.as_bytes())
            .expect("Unable to write temp config");
        f
    }

    // ── load_from_file tests ────────────────────────────────────────────────

    #[test]
    fn test_load_full_config() {
        let tmp = write_tmp_config(FULL_CONFIG);
        let config = load_from_file(tmp.path()).expect("Failed to load full config");

        // [monitord]
        assert_eq!(
            config.monitord.dbus_address,
            "unix:path=/run/dbus/system_bus_socket"
        );
        assert_eq!(config.monitord.dbus_timeout, 5);
        assert!(!config.monitord.daemon);
        assert_eq!(config.monitord.daemon_stats_refresh_secs, 60);
        assert_eq!(config.monitord.key_prefix, "myprefix");

        // [networkd]
        assert!(config.networkd.enabled);
        assert_eq!(
            config.networkd.link_state_dir,
            PathBuf::from("/run/systemd/netif/links")
        );

        // [pid1]
        assert!(config.pid1.enabled);

        // [services]
        assert_eq!(
            config.services,
            HashSet::from(["ssh.service".to_string(), "docker.service".to_string()])
        );

        // [system-state]
        assert!(config.system_state.enabled);

        // [timers]
        assert!(config.timers.enabled);
        assert!(config.timers.allowlist.contains("logrotate.timer"));
        assert!(config.timers.blocklist.contains("apt-daily.timer"));

        // [units]
        assert!(config.units.enabled);
        assert!(config.units.state_stats);
        assert!(config.units.state_stats_time_in_state);
        assert!(config.units.state_stats_allowlist.contains("ssh.service"));
        assert!(config.units.state_stats_blocklist.contains("snapd.service"));
        assert_eq!(config.units.per_unit_concurrency, 16);

        // [machines]
        assert!(!config.machines.enabled);

        // [dbus]
        assert!(config.dbus_stats.enabled);
        assert!(config.dbus_stats.user_stats);
        assert!(!config.dbus_stats.peer_stats);
        assert!(!config.dbus_stats.cgroup_stats);

        // [boot]
        assert!(config.boot_blame.enabled);
        assert_eq!(config.boot_blame.num_slowest_units, 10);
        assert!(config
            .boot_blame
            .allowlist
            .contains("network-wait-online.service"));

        // [verify]
        assert!(config.verify.enabled);
        assert_eq!(config.verify.cache_max_age_secs, 300);
        assert_eq!(config.verify.cache_dir, "/tmp/monitord-test");

        // [security]
        assert!(config.security.enabled);
        assert!(config.security.failed_checks);
        assert_eq!(config.security.cache_max_age_secs, 600);
        assert_eq!(config.security.cache_dir, "/tmp/monitord-test");
        assert!(config.security.allowlist.contains("ssh.service"));
        assert!(config.security.blocklist.contains("noisy.service"));

        // [varlink] - global switch plus the per-collector opt-outs, which
        // default to true so only the section that says otherwise is off.
        assert!(config.varlink.enabled);
        assert!(config.varlink.no_fallback);
        assert!(!config.units.varlink);
        assert!(config.networkd.varlink);
        assert!(config.system_state.varlink);
        assert!(config.machines.varlink);
        assert!(config.boot_blame.varlink);
        assert!(config.verify.varlink);
        assert!(config.use_varlink(&[config.networkd.varlink]));
        assert!(!config.use_varlink(&[config.units.varlink]));
    }

    #[test]
    fn test_load_minimal_config() {
        let tmp = write_tmp_config(MINIMAL_CONFIG);
        let config = load_from_file(tmp.path()).expect("Failed to load minimal config");

        // Minimal config only has [monitord] section; all section-guarded bools
        // that read_config_bool handles return false when the section is absent.
        assert!(!config.networkd.enabled);
        assert!(config.services.is_empty());
        assert!(config.timers.allowlist.is_empty());
    }

    #[test]
    fn test_load_missing_file_returns_error() {
        let result = load_from_file(Path::new("/nonexistent/path/monitord.conf"));
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Failed to load config file"),
            "unexpected error message: {msg}"
        );
    }

    #[test]
    fn test_load_invalid_config_returns_error() {
        let invalid = "[monitord]\ndaemon = notabool\noutput_format = json\n";
        let tmp = write_tmp_config(invalid);
        let result = load_from_file(tmp.path());
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Failed to parse config file"),
            "unexpected error message: {msg}"
        );
    }

    #[test]
    fn test_load_forces_daemon_off() {
        for report_enabled in [true, false] {
            let tmp = write_tmp_config(&format!(
                "[monitord]\ndaemon = true\noutput_format = json\n\n[report]\nenabled = {report_enabled}\n"
            ));
            let config = load_from_file(tmp.path()).expect("Failed to load config");
            assert!(!config.monitord.daemon);
            assert_eq!(config.report.enabled, report_enabled);
        }
        // report enabled without daemon: still parsed, daemon stays off
        let tmp = write_tmp_config(
            "[monitord]\noutput_format = json\n\n[report]\nenabled = true\ncollect = true\n",
        );
        let config = load_from_file(tmp.path()).expect("Failed to load config");
        assert!(!config.monitord.daemon);
        assert!(config.report.enabled);
        assert!(config.report.collect);
    }

    // ── build_from_cli tests ────────────────────────────────────────────────

    #[test]
    fn test_build_from_cli_defaults() {
        let config = build_from_cli(
            "unix:path=/run/dbus/system_bus_socket",
            false, // no_networkd
            Path::new("/run/systemd/netif/links"),
            false, // no_pid1
            false, // no_system_state
            &[],
            false, // no_timers
            &[],
            false, // no_dbus
            false, // no_unit_states
            false, // no_machines
            false, // boot_blame
            5,
            false, // no_boot_cache
            false, // verify
            false, // security
            false, // security_failed_checks
            8,     // per_unit_concurrency
            false, // varlink
            false, // varlink_no_fallback
            false, // no_report_collect
            false, // no_report_serve
        );

        assert_eq!(
            config.monitord.dbus_address,
            "unix:path=/run/dbus/system_bus_socket"
        );
        assert!(config.networkd.enabled);
        assert_eq!(
            config.networkd.link_state_dir,
            PathBuf::from("/run/systemd/netif/links")
        );
        assert!(config.pid1.enabled);
        assert!(config.system_state.enabled);
        assert!(config.services.is_empty());
        assert!(config.timers.enabled);
        assert!(config.timers.allowlist.is_empty());
        assert!(config.dbus_stats.enabled);
        assert!(config.units.state_stats);
        assert!(config.machines.enabled);
        assert!(!config.boot_blame.enabled);
        assert_eq!(config.boot_blame.num_slowest_units, 5);
        assert!(config.boot_blame.cache_enabled);
        assert!(!config.verify.enabled);
        assert!(!config.security.enabled);
        assert!(!config.security.failed_checks);
        assert_eq!(config.units.per_unit_concurrency, 8);
        assert!(!config.varlink.enabled);
        assert!(!config.varlink.no_fallback);
        // systemd-report: collect and serve are on, identifiers blocked
        assert!(config.report.collect);
        assert!(config.report.enabled);
        assert_eq!(
            config.report.metric_blocklist.len(),
            DEFAULT_REPORT_METRIC_BLOCKLIST.len()
        );
        assert!(config
            .report
            .metric_blocklist
            .contains("io.systemd.basic.machineid"));
    }

    #[test]
    fn test_build_from_cli_with_options() {
        let config = build_from_cli(
            "unix:path=/custom/bus",
            true, // no_networkd → networkd disabled
            Path::new("/custom/netif"),
            true, // no_pid1
            true, // no_system_state
            &["ssh.service".to_string(), "docker.service".to_string()],
            true, // no_timers
            &["foo.timer".to_string()],
            true, // no_dbus
            true, // no_unit_states
            true, // no_machines
            true, // boot_blame
            15,
            true, // no_boot_cache
            true, // verify
            true, // security
            true, // security_failed_checks
            32,   // per_unit_concurrency
            true, // varlink
            true, // varlink_no_fallback
            true, // no_report_collect
            true, // no_report_serve
        );

        assert_eq!(config.monitord.dbus_address, "unix:path=/custom/bus");
        assert!(!config.networkd.enabled);
        assert_eq!(
            config.networkd.link_state_dir,
            PathBuf::from("/custom/netif")
        );
        assert!(!config.pid1.enabled);
        assert!(!config.system_state.enabled);
        assert!(config.services.contains("ssh.service"));
        assert!(config.services.contains("docker.service"));
        assert!(!config.timers.enabled);
        assert!(config.timers.allowlist.contains("foo.timer"));
        assert!(!config.dbus_stats.enabled);
        assert!(!config.units.state_stats);
        assert!(!config.machines.enabled);
        assert!(config.boot_blame.enabled);
        assert_eq!(config.boot_blame.num_slowest_units, 15);
        assert!(!config.boot_blame.cache_enabled);
        assert!(config.verify.enabled);
        assert!(config.security.enabled);
        assert!(config.security.failed_checks);
        assert_eq!(config.units.per_unit_concurrency, 32);
        // --varlink flips the master switch; every collector keeps its
        // default-true section toggle, so all of them may use varlink.
        assert!(!config.report.collect);
        assert!(!config.report.enabled);
        assert!(config.varlink.enabled);
        assert!(config.use_varlink(&[config.units.varlink]));
        // --varlink-no-fallback turns a varlink failure into that collector's
        // error rather than a silent D-Bus fallback.
        assert!(config.varlink.no_fallback);
    }
}
