use prometheus_exporter::{
    self,
    prometheus::{register_counter_vec, register_gauge_vec, CounterVec, GaugeVec},
};
use tracing::debug;
use tracing::error;

#[derive(Debug)]
struct NetworkdInterfaceStats {
    address_state: GaugeVec,
    admin_state: GaugeVec,
    carrier_state: GaugeVec,
    ipv4_address_state: GaugeVec,
    ipv6_address_state: GaugeVec,
    oper_state: GaugeVec,
    required_for_online: GaugeVec,
}

#[derive(Debug)]
struct NetworkdStats {
    interfaces: NetworkdInterfaceStats,
    managed_interfaces: GaugeVec,
}

#[derive(Debug)]
struct Pid1Stats {
    pid1_cpu_time_kernel: GaugeVec,
    pid1_cpu_user_kernel: GaugeVec,
    pid1_fd_count: GaugeVec,
    pid1_memeory_usage_bytes: GaugeVec,
    pid1_tasks: GaugeVec,
}

#[derive(Debug)]
struct ServiceStats {
    active_enter_timestamp: GaugeVec,
    active_exit_timestamp: GaugeVec,
    cpuusage_nsec: GaugeVec,
    inactive_exit_timestamp: GaugeVec,
    ioread_bytes: GaugeVec,
    ioread_operations: GaugeVec,
    memory_available: GaugeVec,
    memory_current: GaugeVec,
    nrestarts: GaugeVec,
    processes: GaugeVec,
    restart_usec: GaugeVec,
    state_change_timestamp: GaugeVec,
    status_errno: GaugeVec,
    tasks_current: GaugeVec,
    timeout_clean_usec: GaugeVec,
    watchdog_usec: GaugeVec,
}

#[derive(Debug)]
struct SystemStats {
    system_state: GaugeVec,
}

#[derive(Debug)]
struct UnitStats {
    activating_units: GaugeVec,
    active_units: GaugeVec,
    automount_units: GaugeVec,
    device_units: GaugeVec,
    failed_units: GaugeVec,
    inactive_units: GaugeVec,
    jobs_queued: GaugeVec,
    loaded_units: GaugeVec,
    masked_units: GaugeVec,
    mount_units: GaugeVec,
    not_found_units: GaugeVec,
    path_units: GaugeVec,
    scope_units: GaugeVec,
    service_units: GaugeVec,
    slice_units: GaugeVec,
    socket_units: GaugeVec,
    target_units: GaugeVec,
    timer_units: GaugeVec,
    timer_persistent_units: GaugeVec,
    timer_remain_after_elapse: GaugeVec,
    total_units: GaugeVec,
}

#[derive(Debug)]
struct UnitFilesPromStats {
    generated: GaugeVec,
    transient: GaugeVec,
}

#[derive(Debug)]
struct TimerPromStats {
    accuracy_usec: GaugeVec,
    fixed_random_delay: GaugeVec,
    last_trigger_usec: GaugeVec,
    last_trigger_usec_monotonic: GaugeVec,
    next_elapse_usec_monotonic: GaugeVec,
    next_elapse_usec_realtime: GaugeVec,
    persistent: GaugeVec,
    randomized_delay_usec: GaugeVec,
    remain_after_elapse: GaugeVec,
    service_unit_last_state_change_usec: GaugeVec,
    service_unit_last_state_change_usec_monotonic: GaugeVec,
}

#[derive(Debug)]
struct UnitStatesPromStats {
    active_state: GaugeVec,
    load_state: GaugeVec,
    unhealthy: GaugeVec,
    time_in_state_usecs: GaugeVec,
}

#[derive(Debug)]
struct DBusPromStats {
    serial: GaugeVec,
    active_connections: GaugeVec,
    incomplete_connections: GaugeVec,
    bus_names: GaugeVec,
    peak_bus_names: GaugeVec,
    peak_bus_names_per_connection: GaugeVec,
    match_rules: GaugeVec,
    peak_match_rules: GaugeVec,
    peak_match_rules_per_connection: GaugeVec,
}

#[derive(Debug)]
struct DBusUserPromStats {
    bytes_cur: GaugeVec,
    bytes_max: GaugeVec,
    fds_cur: GaugeVec,
    fds_max: GaugeVec,
    matches_cur: GaugeVec,
    matches_max: GaugeVec,
    objects_cur: GaugeVec,
    objects_max: GaugeVec,
}

#[derive(Debug)]
struct DBusPeerPromStats {
    name_objects: GaugeVec,
    matches: GaugeVec,
    match_bytes: GaugeVec,
    reply_objects: GaugeVec,
    incoming_bytes: GaugeVec,
    incoming_fds: GaugeVec,
    outgoing_bytes: GaugeVec,
    outgoing_fds: GaugeVec,
    activation_request_bytes: GaugeVec,
    activation_request_fds: GaugeVec,
}

#[derive(Debug)]
struct DBusCGroupPromStats {
    name_objects: GaugeVec,
    matches: GaugeVec,
    match_bytes: GaugeVec,
    reply_objects: GaugeVec,
    incoming_bytes: GaugeVec,
    incoming_fds: GaugeVec,
    outgoing_bytes: GaugeVec,
    outgoing_fds: GaugeVec,
    activation_request_bytes: GaugeVec,
    activation_request_fds: GaugeVec,
}

#[derive(Debug)]
struct BootBlamePromStats {
    activation_time_seconds: GaugeVec,
}

#[derive(Debug)]
struct VerifyPromStats {
    total: CounterVec,
    by_type: GaugeVec,
    failed_unit_problems: GaugeVec,
}

/// What the exporter process itself uses, see `monitord::self_stats`.
#[derive(Debug)]
struct SelfPromStats {
    cpu_seconds: CounterVec,
    cpu_throttled_seconds: CounterVec,
    memory_rss_bytes: GaugeVec,
    memory_peak_bytes: GaugeVec,
    memory_anon_bytes: GaugeVec,
    fd_count: GaugeVec,
    fd_limit: GaugeVec,
    threads: GaugeVec,
    major_faults: CounterVec,
    io_read_bytes: CounterVec,
    io_write_bytes: CounterVec,
    pressure_seconds: CounterVec,
}

/// `systemd-analyze security` scores, see `monitord::security`.
#[derive(Debug)]
struct SecurityPromStats {
    exposure: GaugeVec,
    predicate: GaugeVec,
    failed_check_exposure: GaugeVec,
    analyzer_info: GaugeVec,
}

#[derive(Debug)]
struct VarlinkUsagePromStats {
    usage: GaugeVec,
}

/// Metrics passed through from other systemd-report sources
/// (`[report] collect`), see `monitord::report_collector`.
#[derive(Debug)]
struct ReportPromStats {
    up: GaugeVec,
    dropped_metrics: GaugeVec,
    colliding_metrics: GaugeVec,
    metric: GaugeVec,
    info: GaugeVec,
}

#[derive(Debug)]
struct CollectionStats {
    stat_collection_run_time_ms: GaugeVec,
}

#[derive(Debug)]
struct CollectorTimingPromStats {
    start_offset_ms: GaugeVec,
    elapsed_ms: GaugeVec,
    success: GaugeVec,
}

#[derive(Debug)]
struct UnitsCollectionTimingsPromStats {
    list_units_ms: GaugeVec,
    unit_files_ms: GaugeVec,
    per_unit_loop_ms: GaugeVec,
    timer_dbus_fetches: GaugeVec,
    state_dbus_fetches: GaugeVec,
    service_dbus_fetches: GaugeVec,
}

#[derive(Debug)]
struct VersionPromStats {
    version_major: GaugeVec,
    version_info: GaugeVec,
}

#[derive(Debug)]
struct MachinePromStats {
    system_state: GaugeVec,
    activating_units: GaugeVec,
    active_units: GaugeVec,
    automount_units: GaugeVec,
    device_units: GaugeVec,
    failed_units: GaugeVec,
    inactive_units: GaugeVec,
    jobs_queued: GaugeVec,
    loaded_units: GaugeVec,
    masked_units: GaugeVec,
    mount_units: GaugeVec,
    not_found_units: GaugeVec,
    path_units: GaugeVec,
    scope_units: GaugeVec,
    service_units: GaugeVec,
    slice_units: GaugeVec,
    socket_units: GaugeVec,
    target_units: GaugeVec,
    timer_units: GaugeVec,
    timer_persistent_units: GaugeVec,
    timer_remain_after_elapse: GaugeVec,
    total_units: GaugeVec,
    pid1_cpu_time_kernel: GaugeVec,
    pid1_cpu_user_kernel: GaugeVec,
    pid1_fd_count: GaugeVec,
    pid1_memory_usage_bytes: GaugeVec,
    pid1_tasks: GaugeVec,
    networkd_managed_interfaces: GaugeVec,
    service_active_enter_timestamp: GaugeVec,
    service_active_exit_timestamp: GaugeVec,
    service_cpuusage_nsec: GaugeVec,
    service_inactive_exit_timestamp: GaugeVec,
    service_ioread_bytes: GaugeVec,
    service_ioread_operations: GaugeVec,
    service_memory_available: GaugeVec,
    service_memory_current: GaugeVec,
    service_nrestarts: GaugeVec,
    service_processes: GaugeVec,
    service_restart_usec: GaugeVec,
    service_state_change_timestamp: GaugeVec,
    service_status_errno: GaugeVec,
    service_tasks_current: GaugeVec,
    service_timeout_clean_usec: GaugeVec,
    service_watchdog_usec: GaugeVec,
    boot_blame_activation_time_seconds: GaugeVec,
    verify_total: CounterVec,
    verify_by_type: GaugeVec,
    verify_failed_unit_problems: GaugeVec,
    version_major: GaugeVec,
    version_info: GaugeVec,
    timer_accuracy_usec: GaugeVec,
    timer_fixed_random_delay: GaugeVec,
    timer_last_trigger_usec: GaugeVec,
    timer_last_trigger_usec_monotonic: GaugeVec,
    timer_next_elapse_usec_monotonic: GaugeVec,
    timer_next_elapse_usec_realtime: GaugeVec,
    timer_stat_persistent: GaugeVec,
    timer_randomized_delay_usec: GaugeVec,
    timer_stat_remain_after_elapse: GaugeVec,
    timer_service_unit_last_state_change_usec: GaugeVec,
    timer_service_unit_last_state_change_usec_monotonic: GaugeVec,
    unit_state_active_state: GaugeVec,
    unit_state_load_state: GaugeVec,
    unit_state_unhealthy: GaugeVec,
    unit_state_time_in_state_usecs: GaugeVec,
    unit_files_generated: GaugeVec,
    unit_files_transient: GaugeVec,
    units_collection_list_units_ms: GaugeVec,
    units_collection_unit_files_ms: GaugeVec,
    units_collection_per_unit_loop_ms: GaugeVec,
    units_collection_timer_dbus_fetches: GaugeVec,
    units_collection_state_dbus_fetches: GaugeVec,
    units_collection_service_dbus_fetches: GaugeVec,
    varlink_usage: GaugeVec,
}

#[derive(Debug)]
pub struct MonitordPromStats {
    networkd: NetworkdStats,
    pid1: Pid1Stats,
    services: ServiceStats,
    system: SystemStats,
    units: UnitStats,
    unit_files: UnitFilesPromStats,
    timers: TimerPromStats,
    unit_states: UnitStatesPromStats,
    dbus: DBusPromStats,
    dbus_users: DBusUserPromStats,
    dbus_peers: DBusPeerPromStats,
    dbus_cgroups: DBusCGroupPromStats,
    version: VersionPromStats,
    machines: MachinePromStats,
    boot_blame: BootBlamePromStats,
    verify: VerifyPromStats,
    security: SecurityPromStats,
    self_stats: SelfPromStats,
    collection: CollectionStats,
    collector_timings: CollectorTimingPromStats,
    units_collection: UnitsCollectionTimingsPromStats,
    varlink_usage: VarlinkUsagePromStats,
    report: ReportPromStats,
}

/// Collector name / transport pairs in the order monitord's flat JSON emits
/// them (`varlink_usage.<collector>`).
///
/// `None` means the collector didn't run (disabled in config) or has no
/// varlink path at all (`pid1`, `dbus`) -- callers skip those so the series
/// that are present are exactly the enabled set, which is what makes
/// `avg(monitord_varlink_usage)` a meaningful adoption ratio.
fn varlink_usage_fields(
    usage: &monitord::VarlinkUsage,
) -> [(&'static str, Option<monitord::CollectorTransport>); 7] {
    [
        ("version", usage.version),
        ("system_state", usage.system_state),
        ("units", usage.units),
        ("networkd", usage.networkd),
        ("machines", usage.machines),
        ("boot_blame", usage.boot_blame),
        ("verify", usage.verify),
    ]
}

/// The leading number of a systemd version, 0 if it has none. Any separator can
/// follow it, as in `262-1.fc46` or `262~rc3-1.fc46`.
fn version_major(version: &str) -> f64 {
    let digits = version.bytes().take_while(u8::is_ascii_digit).count();
    version[..digits].parse::<u32>().unwrap_or(0) as f64
}

impl NetworkdInterfaceStats {
    /// Drop every per-interface series so one that vanished stops being exported.
    /// Called before each repopulate.
    pub fn reset_all(&self) {
        self.address_state.reset();
        self.admin_state.reset();
        self.carrier_state.reset();
        self.ipv4_address_state.reset();
        self.ipv6_address_state.reset();
        self.oper_state.reset();
        self.required_for_online.reset();
    }

    pub fn new() -> NetworkdInterfaceStats {
        let labels = vec!["interface_name"];
        NetworkdInterfaceStats {
            address_state: register_gauge_vec!(
                "monitord_networkd_address_state",
                "Protocol independent address states (Need to find a better explanation)",
                &labels,
            ).unwrap(),
            admin_state: register_gauge_vec!(
                "monitord_networkd_admin_state",
                "Is the interface configured to be operational (Double check)",
                &labels,
            ).unwrap(),
            carrier_state: register_gauge_vec!(
                "monitord_networkd_carrier_state",
                "Does the link have physical signal or not",
                &labels,
            ).unwrap(),
            ipv4_address_state: register_gauge_vec!(
                "monitord_networkd_ipv4_address_state",
                "Deprecated IP on the interface operational state",
                &labels,
            ).unwrap(),
            ipv6_address_state: register_gauge_vec!(
                "monitord_networkd_ipv6_address_state",
                "IPv6 on the interface operational state",
                &labels,
            ).unwrap(),
            oper_state: register_gauge_vec!(
                "monitord_networkd_oper_state",
                "Interface overall operational state",
                &labels,
            ).unwrap(),
            required_for_online: register_gauge_vec!(
                "monitord_networkd_required_for_online",
                "Bool state of systemd being configured to wait for this interface to come online before network online target.",
                &labels,
            ).unwrap(),
        }
    }
}

impl NetworkdStats {
    pub fn new() -> NetworkdStats {
        NetworkdStats {
            interfaces: NetworkdInterfaceStats::new(),
            managed_interfaces: register_gauge_vec!(
                "monitord_networkd_managed_interfaces",
                "Count of interfaces networkd manages",
                &[],
            )
            .unwrap(),
        }
    }
}

impl Pid1Stats {
    pub fn new() -> Pid1Stats {
        Pid1Stats {
            pid1_cpu_time_kernel: register_gauge_vec!(
                "monitord_pid1_cpu_time_kernel",
                "CPU time used by PID1",
                &[],
            )
            .unwrap(),
            pid1_cpu_user_kernel: register_gauge_vec!(
                "monitord_pid1_cpu_user_kernel",
                "CPU user space time used by PID1",
                &[],
            )
            .unwrap(),
            pid1_fd_count: register_gauge_vec!(
                "monitord_pid1_fd_count",
                "Open file descriptors for PID1",
                &[],
            )
            .unwrap(),
            pid1_memeory_usage_bytes: register_gauge_vec!(
                "monitord_pid1_memory_usage_bytes",
                "Memory usage in bytes for PID1",
                &[],
            )
            .unwrap(),
            pid1_tasks: register_gauge_vec!(
                "monitord_pid1_tasks",
                "Processes / threads of PID1",
                &[],
            )
            .unwrap(),
        }
    }
}

impl ServiceStats {
    /// Drop every per-service series so one that vanished (unit removed, transient
    /// unit garbage-collected) stops being exported instead of reporting its last
    /// value forever. Called before each repopulate.
    pub fn reset_all(&self) {
        self.active_enter_timestamp.reset();
        self.active_exit_timestamp.reset();
        self.cpuusage_nsec.reset();
        self.inactive_exit_timestamp.reset();
        self.ioread_bytes.reset();
        self.ioread_operations.reset();
        self.memory_available.reset();
        self.memory_current.reset();
        self.nrestarts.reset();
        self.processes.reset();
        self.restart_usec.reset();
        self.state_change_timestamp.reset();
        self.status_errno.reset();
        self.tasks_current.reset();
        self.timeout_clean_usec.reset();
        self.watchdog_usec.reset();
    }

    pub fn new() -> ServiceStats {
        let labels = &["service_name"];
        ServiceStats {
            active_enter_timestamp: register_gauge_vec!(
                "monitord_service_active_enter_timestamp",
                "Active enter timestamp",
                labels,
            )
            .unwrap(),
            active_exit_timestamp: register_gauge_vec!(
                "monitord_service_active_exit_timestamp",
                "Active exti timestamp",
                labels,
            )
            .unwrap(),
            cpuusage_nsec: register_gauge_vec!(
                "monitord_service_cpuusage_nsec",
                "CPU usage nano seconds",
                labels,
            )
            .unwrap(),
            inactive_exit_timestamp: register_gauge_vec!(
                "monitord_service_inactive_exit_timestamp",
                "Inactive exit timestamp",
                labels,
            )
            .unwrap(),
            ioread_bytes: register_gauge_vec!(
                "monitord_service_ioread_bytes",
                "IO bytes read",
                labels,
            )
            .unwrap(),
            ioread_operations: register_gauge_vec!(
                "monitord_service_ioread_operations",
                "IO Opertations",
                labels,
            )
            .unwrap(),
            memory_available: register_gauge_vec!(
                "monitord_service_memory_available",
                "Memory available",
                labels,
            )
            .unwrap(),
            memory_current: register_gauge_vec!(
                "monitord_service_memory_current",
                "Memory currently in use",
                labels,
            )
            .unwrap(),
            nrestarts: register_gauge_vec!(
                "monitord_service_nrestarts",
                "Count of automatic restarts of the service",
                labels,
            )
            .unwrap(),
            processes: register_gauge_vec!(
                "monitord_service_processes",
                "Count of processes",
                labels,
            )
            .unwrap(),
            restart_usec: register_gauge_vec!(
                "monitord_service_restart_usec",
                "Restart time in usecs",
                labels,
            )
            .unwrap(),
            state_change_timestamp: register_gauge_vec!(
                "monitord_service_state_chage_timestamp",
                "Last unit state change timestamp",
                labels,
            )
            .unwrap(),
            status_errno: register_gauge_vec!(
                "monitord_service_status_errno",
                "Status error number",
                labels,
            )
            .unwrap(),
            tasks_current: register_gauge_vec!(
                "monitord_service_tasks_current",
                "Tasks current (processes + threads)",
                labels,
            )
            .unwrap(),
            timeout_clean_usec: register_gauge_vec!(
                "monitord_service_timeout_clean_usec",
                "Clean timeout usecs",
                labels,
            )
            .unwrap(),
            watchdog_usec: register_gauge_vec!(
                "monitord_service_watchdog_usec",
                "Watchdog runtime usecs",
                labels,
            )
            .unwrap(),
        }
    }
}

impl SystemStats {
    pub fn new() -> SystemStats {
        let no_labels = &[];
        SystemStats {
            system_state: register_gauge_vec!(
                "monitord_system_state",
                "systemd system state - Refer to monitord enum for meaning",
                no_labels,
            )
            .unwrap(),
        }
    }
}

impl UnitStats {
    pub fn new() -> UnitStats {
        let no_labels = &[];
        UnitStats {
            activating_units: register_gauge_vec!(
                "monitord_units_activating_units",
                "Count of units currently activating (in the process of being started)",
                no_labels,
            )
            .unwrap(),
            active_units: register_gauge_vec!(
                "monitord_units_active_units",
                "Count of all active units",
                no_labels,
            )
            .unwrap(),
            automount_units: register_gauge_vec!(
                "monitord_units_automount_units",
                "Count of all automount units",
                no_labels,
            )
            .unwrap(),
            device_units: register_gauge_vec!(
                "monitord_units_device_units",
                "Count of device units",
                no_labels,
            )
            .unwrap(),
            failed_units: register_gauge_vec!(
                "monitord_units_failed_units",
                "Count of failed units - delete or fix",
                no_labels,
            )
            .unwrap(),
            inactive_units: register_gauge_vec!(
                "monitord_units_inactive_units",
                "Count of inactive units",
                no_labels,
            )
            .unwrap(),
            jobs_queued: register_gauge_vec!(
                "monitord_units_jobs_queued",
                "systemd jobs queued - Add what a job is ...",
                no_labels,
            )
            .unwrap(),
            loaded_units: register_gauge_vec!(
                "monitord_units_loaded_units",
                "Count of loaded units",
                no_labels,
            )
            .unwrap(),
            masked_units: register_gauge_vec!(
                "monitord_units_masked_units",
                "Count of masked units",
                no_labels,
            )
            .unwrap(),
            mount_units: register_gauge_vec!(
                "monitord_units_mount_units",
                "Count of mount units",
                no_labels,
            )
            .unwrap(),
            not_found_units: register_gauge_vec!(
                "monitord_units_not_found_units",
                "Count of not found units",
                no_labels,
            )
            .unwrap(),
            path_units: register_gauge_vec!(
                "monitord_units_path_units",
                "Count of path units",
                no_labels,
            )
            .unwrap(),
            scope_units: register_gauge_vec!(
                "monitord_units_scope_units",
                "Count of scope units",
                no_labels,
            )
            .unwrap(),
            service_units: register_gauge_vec!(
                "monitord_units_service_units",
                "Count of service units",
                no_labels,
            )
            .unwrap(),
            slice_units: register_gauge_vec!(
                "monitord_units_slice_units",
                "Count of slice units",
                no_labels,
            )
            .unwrap(),
            socket_units: register_gauge_vec!(
                "monitord_units_socket_units",
                "Count of socket units",
                no_labels,
            )
            .unwrap(),
            target_units: register_gauge_vec!(
                "monitord_units_target_units",
                "Count of target units",
                no_labels,
            )
            .unwrap(),
            timer_units: register_gauge_vec!(
                "monitord_units_timer_units",
                "Count of timer units",
                no_labels,
            )
            .unwrap(),
            timer_persistent_units: register_gauge_vec!(
                "monitord_units_timer_persistent_units",
                "Count of timer units with persistent enabled",
                no_labels,
            )
            .unwrap(),
            timer_remain_after_elapse: register_gauge_vec!(
                "monitord_units_timer_remain_after_elapse",
                "Count of timer units with remain after elapse enabled",
                no_labels,
            )
            .unwrap(),
            total_units: register_gauge_vec!(
                "monitord_units_total_units",
                "Count of total systemd units",
                no_labels,
            )
            .unwrap(),
        }
    }
}

impl TimerPromStats {
    /// Drop every per-timer series so one that vanished (unit removed, transient
    /// unit garbage-collected) stops being exported instead of reporting its last
    /// value forever. Called before each repopulate.
    pub fn reset_all(&self) {
        self.accuracy_usec.reset();
        self.fixed_random_delay.reset();
        self.last_trigger_usec.reset();
        self.last_trigger_usec_monotonic.reset();
        self.next_elapse_usec_monotonic.reset();
        self.next_elapse_usec_realtime.reset();
        self.persistent.reset();
        self.randomized_delay_usec.reset();
        self.remain_after_elapse.reset();
        self.service_unit_last_state_change_usec.reset();
        self.service_unit_last_state_change_usec_monotonic.reset();
    }

    pub fn new() -> TimerPromStats {
        let labels = &["timer_name"];
        TimerPromStats {
            accuracy_usec: register_gauge_vec!(
                "monitord_timer_accuracy_usec",
                "Timer accuracy in microseconds",
                labels,
            )
            .unwrap(),
            fixed_random_delay: register_gauge_vec!(
                "monitord_timer_fixed_random_delay",
                "Whether timer has fixed random delay",
                labels,
            )
            .unwrap(),
            last_trigger_usec: register_gauge_vec!(
                "monitord_timer_last_trigger_usec",
                "Last trigger time in microseconds",
                labels,
            )
            .unwrap(),
            last_trigger_usec_monotonic: register_gauge_vec!(
                "monitord_timer_last_trigger_usec_monotonic",
                "Last trigger time in monotonic microseconds",
                labels,
            )
            .unwrap(),
            next_elapse_usec_monotonic: register_gauge_vec!(
                "monitord_timer_next_elapse_usec_monotonic",
                "Next elapse time in monotonic microseconds",
                labels,
            )
            .unwrap(),
            next_elapse_usec_realtime: register_gauge_vec!(
                "monitord_timer_next_elapse_usec_realtime",
                "Next elapse time in realtime microseconds",
                labels,
            )
            .unwrap(),
            persistent: register_gauge_vec!(
                "monitord_timer_persistent",
                "Whether timer is persistent",
                labels,
            )
            .unwrap(),
            randomized_delay_usec: register_gauge_vec!(
                "monitord_timer_randomized_delay_usec",
                "Randomized delay in microseconds",
                labels,
            )
            .unwrap(),
            remain_after_elapse: register_gauge_vec!(
                "monitord_timer_remain_after_elapse",
                "Whether timer remains after elapse",
                labels,
            )
            .unwrap(),
            service_unit_last_state_change_usec: register_gauge_vec!(
                "monitord_timer_service_unit_last_state_change_usec",
                "Service unit last state change in microseconds",
                labels,
            )
            .unwrap(),
            service_unit_last_state_change_usec_monotonic: register_gauge_vec!(
                "monitord_timer_service_unit_last_state_change_usec_monotonic",
                "Service unit last state change in monotonic microseconds",
                labels,
            )
            .unwrap(),
        }
    }
}

impl UnitFilesPromStats {
    pub fn new() -> UnitFilesPromStats {
        let labels = &["scope", "unit_type"];
        UnitFilesPromStats {
            generated: register_gauge_vec!(
                "monitord_unit_files_generated",
                "Count of generated unit files by scope and unit type",
                labels,
            )
            .unwrap(),
            transient: register_gauge_vec!(
                "monitord_unit_files_transient",
                "Count of transient unit files by scope and unit type",
                labels,
            )
            .unwrap(),
        }
    }
}

impl UnitStatesPromStats {
    /// Drop every per-unit series so one that vanished (unit removed, transient
    /// unit garbage-collected) stops being exported instead of reporting its last
    /// value forever. Called before each repopulate.
    pub fn reset_all(&self) {
        self.active_state.reset();
        self.load_state.reset();
        self.unhealthy.reset();
        self.time_in_state_usecs.reset();
    }

    pub fn new() -> UnitStatesPromStats {
        let labels = &["unit_name"];
        UnitStatesPromStats {
            active_state: register_gauge_vec!(
                "monitord_unit_active_state",
                "Unit active state as numeric systemd ActiveState value; see systemd.unit(5) for mapping",
                labels,
            )
            .unwrap(),
            load_state: register_gauge_vec!(
                "monitord_unit_load_state",
                "Unit load state as numeric systemd LoadState value; see systemd.unit(5) for mapping",
                labels,
            )
            .unwrap(),
            unhealthy: register_gauge_vec!(
                "monitord_unit_unhealthy",
                "Whether unit is unhealthy",
                labels,
            )
            .unwrap(),
            time_in_state_usecs: register_gauge_vec!(
                "monitord_unit_time_in_state_usecs",
                "Time in current state in microseconds",
                labels,
            )
            .unwrap(),
        }
    }
}

impl DBusPromStats {
    pub fn new() -> DBusPromStats {
        let no_labels = &[];
        DBusPromStats {
            serial: register_gauge_vec!("monitord_dbus_serial", "D-Bus serial number", no_labels,)
                .unwrap(),
            active_connections: register_gauge_vec!(
                "monitord_dbus_active_connections",
                "D-Bus active connections",
                no_labels,
            )
            .unwrap(),
            incomplete_connections: register_gauge_vec!(
                "monitord_dbus_incomplete_connections",
                "D-Bus incomplete connections",
                no_labels,
            )
            .unwrap(),
            bus_names:
                register_gauge_vec!("monitord_dbus_bus_names", "D-Bus bus names", no_labels,)
                    .unwrap(),
            peak_bus_names: register_gauge_vec!(
                "monitord_dbus_peak_bus_names",
                "D-Bus peak bus names",
                no_labels,
            )
            .unwrap(),
            peak_bus_names_per_connection: register_gauge_vec!(
                "monitord_dbus_peak_bus_names_per_connection",
                "D-Bus peak bus names per connection",
                no_labels,
            )
            .unwrap(),
            match_rules: register_gauge_vec!(
                "monitord_dbus_match_rules",
                "D-Bus match rules",
                no_labels,
            )
            .unwrap(),
            peak_match_rules: register_gauge_vec!(
                "monitord_dbus_peak_match_rules",
                "D-Bus peak match rules",
                no_labels,
            )
            .unwrap(),
            peak_match_rules_per_connection: register_gauge_vec!(
                "monitord_dbus_peak_match_rules_per_connection",
                "D-Bus peak match rules per connection",
                no_labels,
            )
            .unwrap(),
        }
    }
}

impl DBusUserPromStats {
    /// Drop every per-user series so one that vanished stops being exported.
    /// Called before each repopulate.
    pub fn reset_all(&self) {
        self.bytes_cur.reset();
        self.bytes_max.reset();
        self.fds_cur.reset();
        self.fds_max.reset();
        self.matches_cur.reset();
        self.matches_max.reset();
        self.objects_cur.reset();
        self.objects_max.reset();
    }

    pub fn new() -> DBusUserPromStats {
        let labels = &["uid"];
        DBusUserPromStats {
            bytes_cur: register_gauge_vec!(
                "monitord_dbus_user_bytes_cur",
                "Current byte quota usage",
                labels,
            )
            .unwrap(),
            bytes_max: register_gauge_vec!(
                "monitord_dbus_user_bytes_max",
                "Max byte quota",
                labels,
            )
            .unwrap(),
            fds_cur: register_gauge_vec!(
                "monitord_dbus_user_fds_cur",
                "Current FD quota usage",
                labels,
            )
            .unwrap(),
            fds_max: register_gauge_vec!("monitord_dbus_user_fds_max", "Max FD quota", labels,)
                .unwrap(),
            matches_cur: register_gauge_vec!(
                "monitord_dbus_user_matches_cur",
                "Current match rule quota usage",
                labels,
            )
            .unwrap(),
            matches_max: register_gauge_vec!(
                "monitord_dbus_user_matches_max",
                "Max match rule quota",
                labels,
            )
            .unwrap(),
            objects_cur: register_gauge_vec!(
                "monitord_dbus_user_objects_cur",
                "Current object quota usage",
                labels,
            )
            .unwrap(),
            objects_max: register_gauge_vec!(
                "monitord_dbus_user_objects_max",
                "Max object quota",
                labels,
            )
            .unwrap(),
        }
    }
}

impl DBusPeerPromStats {
    /// Drop every per-peer series so one that vanished stops being exported.
    /// Called before each repopulate.
    pub fn reset_all(&self) {
        self.name_objects.reset();
        self.matches.reset();
        self.match_bytes.reset();
        self.reply_objects.reset();
        self.incoming_bytes.reset();
        self.incoming_fds.reset();
        self.outgoing_bytes.reset();
        self.outgoing_fds.reset();
        self.activation_request_bytes.reset();
        self.activation_request_fds.reset();
    }

    pub fn new() -> DBusPeerPromStats {
        let labels = &["peer_id"];
        DBusPeerPromStats {
            name_objects: register_gauge_vec!(
                "monitord_dbus_peer_name_objects",
                "D-Bus peer name objects",
                labels,
            )
            .unwrap(),
            matches: register_gauge_vec!(
                "monitord_dbus_peer_matches",
                "D-Bus peer matches",
                labels,
            )
            .unwrap(),
            match_bytes: register_gauge_vec!(
                "monitord_dbus_peer_match_bytes",
                "D-Bus peer match bytes",
                labels,
            )
            .unwrap(),
            reply_objects: register_gauge_vec!(
                "monitord_dbus_peer_reply_objects",
                "D-Bus peer reply objects",
                labels,
            )
            .unwrap(),
            incoming_bytes: register_gauge_vec!(
                "monitord_dbus_peer_incoming_bytes",
                "D-Bus peer incoming bytes",
                labels,
            )
            .unwrap(),
            incoming_fds: register_gauge_vec!(
                "monitord_dbus_peer_incoming_fds",
                "D-Bus peer incoming file descriptors",
                labels,
            )
            .unwrap(),
            outgoing_bytes: register_gauge_vec!(
                "monitord_dbus_peer_outgoing_bytes",
                "D-Bus peer outgoing bytes",
                labels,
            )
            .unwrap(),
            outgoing_fds: register_gauge_vec!(
                "monitord_dbus_peer_outgoing_fds",
                "D-Bus peer outgoing file descriptors",
                labels,
            )
            .unwrap(),
            activation_request_bytes: register_gauge_vec!(
                "monitord_dbus_peer_activation_request_bytes",
                "D-Bus peer activation request bytes",
                labels,
            )
            .unwrap(),
            activation_request_fds: register_gauge_vec!(
                "monitord_dbus_peer_activation_request_fds",
                "D-Bus peer activation request file descriptors",
                labels,
            )
            .unwrap(),
        }
    }
}

impl DBusCGroupPromStats {
    pub fn new() -> DBusCGroupPromStats {
        let labels = &["cgroup_name"];
        DBusCGroupPromStats {
            name_objects: register_gauge_vec!(
                "monitord_dbus_cgroup_name_objects",
                "D-Bus cgroup name objects",
                labels,
            )
            .unwrap(),
            matches: register_gauge_vec!(
                "monitord_dbus_cgroup_matches",
                "D-Bus cgroup matches",
                labels,
            )
            .unwrap(),
            match_bytes: register_gauge_vec!(
                "monitord_dbus_cgroup_match_bytes",
                "D-Bus cgroup match bytes",
                labels,
            )
            .unwrap(),
            reply_objects: register_gauge_vec!(
                "monitord_dbus_cgroup_reply_objects",
                "D-Bus cgroup reply objects",
                labels,
            )
            .unwrap(),
            incoming_bytes: register_gauge_vec!(
                "monitord_dbus_cgroup_incoming_bytes",
                "D-Bus cgroup incoming bytes",
                labels,
            )
            .unwrap(),
            incoming_fds: register_gauge_vec!(
                "monitord_dbus_cgroup_incoming_fds",
                "D-Bus cgroup incoming file descriptors",
                labels,
            )
            .unwrap(),
            outgoing_bytes: register_gauge_vec!(
                "monitord_dbus_cgroup_outgoing_bytes",
                "D-Bus cgroup outgoing bytes",
                labels,
            )
            .unwrap(),
            outgoing_fds: register_gauge_vec!(
                "monitord_dbus_cgroup_outgoing_fds",
                "D-Bus cgroup outgoing file descriptors",
                labels,
            )
            .unwrap(),
            activation_request_bytes: register_gauge_vec!(
                "monitord_dbus_cgroup_activation_request_bytes",
                "D-Bus cgroup activation request bytes",
                labels,
            )
            .unwrap(),
            activation_request_fds: register_gauge_vec!(
                "monitord_dbus_cgroup_activation_request_fds",
                "D-Bus cgroup activation request file descriptors",
                labels,
            )
            .unwrap(),
        }
    }

    pub fn reset_all(&self) {
        self.name_objects.reset();
        self.matches.reset();
        self.match_bytes.reset();
        self.reply_objects.reset();
        self.incoming_bytes.reset();
        self.incoming_fds.reset();
        self.outgoing_bytes.reset();
        self.outgoing_fds.reset();
        self.activation_request_bytes.reset();
        self.activation_request_fds.reset();
    }
}

impl SecurityPromStats {
    pub fn new() -> SecurityPromStats {
        SecurityPromStats {
            exposure: register_gauge_vec!(
                "monitord_security_exposure",
                "systemd-analyze security exposure of the service, from 0.0 (best) to 10.0 (worst)",
                &["service_name"],
            )
            .unwrap(),
            predicate: register_gauge_vec!(
                "monitord_security_predicate",
                "systemd's rating of the exposure: 0 = unknown, 1 = PERFECT, 2 = SAFE, 3 = OK, 4 = MEDIUM, 5 = EXPOSED, 6 = UNSAFE, 7 = DANGEROUS",
                &["service_name"],
            )
            .unwrap(),
            failed_check_exposure: register_gauge_vec!(
                "monitord_security_failed_check_exposure",
                "What a failed systemd-analyze security check adds to the exposure of the service. Passed checks have no series",
                &["service_name", "check"],
            )
            .unwrap(),
            analyzer_info: register_gauge_vec!(
                "monitord_security_analyzer_info",
                "Always 1. Version of the systemd-analyze that did the scoring; checks differ between versions",
                &["version"],
            )
            .unwrap(),
        }
    }

    /// Reset, then set every score. With no stats (the collector failed) all
    /// series drop out rather than serve stale scores.
    fn populate(&self, security_stats: Option<&monitord::security::SecurityStats>) {
        self.exposure.reset();
        self.predicate.reset();
        self.failed_check_exposure.reset();
        self.analyzer_info.reset();
        let Some(security_stats) = security_stats else {
            return;
        };
        self.analyzer_info
            .with_label_values(&[security_stats.analyzer_version.as_str()])
            .set(1.0);
        for (service_name, service) in &security_stats.services {
            let service_name = service_name.as_str();
            self.exposure
                .with_label_values(&[service_name])
                .set(service.exposure);
            self.predicate
                .with_label_values(&[service_name])
                .set((service.predicate as u8) as f64);
            // None even with failed_checks on if the service went away before
            // monitord read its checks. The next scrape collects again.
            for (check, exposure) in service.failed_checks.iter().flatten() {
                self.failed_check_exposure
                    .with_label_values(&[service_name, check.as_str()])
                    .set(*exposure);
            }
        }
    }
}

impl VarlinkUsagePromStats {
    pub fn new() -> VarlinkUsagePromStats {
        VarlinkUsagePromStats {
            usage: register_gauge_vec!(
                "monitord_varlink_usage",
                "1 if varlink served this collector on the last run, 0 if it fell back to D-Bus (or files for networkd). Collectors with no varlink path (pid1, dbus) and disabled collectors have no series",
                &["collector"],
            )
            .unwrap(),
        }
    }
}

impl ReportPromStats {
    pub fn new() -> ReportPromStats {
        let labels = &["source"];
        ReportPromStats {
            up: register_gauge_vec!(
                "monitord_report_source_up",
                "1 if the systemd-report source answered io.systemd.Metrics.List on the last run",
                labels,
            )
            .unwrap(),
            dropped_metrics: register_gauge_vec!(
                "monitord_report_source_dropped_metrics",
                "Metrics the systemd-report source returned but were dropped (bad name, no source prefix, or past the per-source cap)",
                labels,
            )
            .unwrap(),
            colliding_metrics: register_gauge_vec!(
                "monitord_report_source_colliding_metrics",
                "Metrics from the systemd-report source left out because their key was already taken",
                labels,
            )
            .unwrap(),
            metric: register_gauge_vec!(
                "monitord_report_metric",
                "Numeric value passed through from a systemd-report source. metric is monitord's flat key: the metric name without the source prefix, then .<object> and .<field>_<value> parts. Booleans are 0/1; strings are in monitord_report_info",
                &["source", "metric"],
            )
            .unwrap(),
            info: register_gauge_vec!(
                "monitord_report_info",
                "Always 1. A string value passed through from a systemd-report source, in the value label; metric is keyed as in monitord_report_metric",
                &["source", "metric", "value"],
            )
            .unwrap(),
        }
    }

    pub fn reset_all(&self) {
        self.up.reset();
        self.dropped_metrics.reset();
        self.colliding_metrics.reset();
        self.metric.reset();
        self.info.reset();
    }

    /// Reset, then set every source and numeric metric in `report`.
    fn populate(&self, report: &monitord::report_collector::ReportStats) {
        self.reset_all();
        for (source, report_source) in report.iter() {
            let labels = &[source.as_str()];
            self.up
                .with_label_values(labels)
                .set(if report_source.up { 1.0 } else { 0.0 });
            self.dropped_metrics
                .with_label_values(labels)
                .set(report_source.dropped_metrics as f64);
            self.colliding_metrics
                .with_label_values(labels)
                .set(report_source.colliding_metrics as f64);
            let mut leaves = Vec::new();
            for (key, value) in report_source.metrics.iter() {
                monitord::report_collector::flat_leaves(key.clone(), value, &mut leaves);
            }
            // Numbers go on the gauge; strings (versions, names, ...) become
            // the value label of an info series so the gauge keeps one series
            // per metric.
            for (key, value) in leaves {
                if let Some(number) = value.as_f64() {
                    self.metric
                        .with_label_values(&[source.as_str(), key.as_str()])
                        .set(number);
                } else if let Some(string) = value.as_str() {
                    self.info
                        .with_label_values(&[source.as_str(), key.as_str(), string])
                        .set(1.0);
                }
            }
        }
    }
}

impl CollectionStats {
    pub fn new() -> CollectionStats {
        CollectionStats {
            stat_collection_run_time_ms: register_gauge_vec!(
                "monitord_stat_collection_run_time_ms",
                "End-to-end duration of the last monitord stat collection run in milliseconds",
                &[],
            )
            .unwrap(),
        }
    }
}

impl CollectorTimingPromStats {
    pub fn new() -> CollectorTimingPromStats {
        let labels = &["collector"];
        CollectorTimingPromStats {
            start_offset_ms: register_gauge_vec!(
                "monitord_collector_start_offset_ms",
                "Milliseconds from the top of the collection cycle until this collector's future was first polled",
                labels,
            )
            .unwrap(),
            elapsed_ms: register_gauge_vec!(
                "monitord_collector_elapsed_ms",
                "Milliseconds from first poll to completion for this collector",
                labels,
            )
            .unwrap(),
            success: register_gauge_vec!(
                "monitord_collector_success",
                "1 if the collector returned Ok in the last run, 0 otherwise",
                labels,
            )
            .unwrap(),
        }
    }
}

impl UnitsCollectionTimingsPromStats {
    pub fn new() -> UnitsCollectionTimingsPromStats {
        UnitsCollectionTimingsPromStats {
            list_units_ms: register_gauge_vec!(
                "monitord_units_collection_list_units_ms",
                "Milliseconds for the systemd ListUnits D-Bus call (one batched call returning all units)",
                &[],
            )
            .unwrap(),
            unit_files_ms: register_gauge_vec!(
                "monitord_units_collection_unit_files_ms",
                "Milliseconds for filesystem unit file stats collection",
                &[],
            )
            .unwrap(),
            per_unit_loop_ms: register_gauge_vec!(
                "monitord_units_collection_per_unit_loop_ms",
                "Milliseconds spent in the per-unit parse loop, including any per-unit D-Bus calls",
                &[],
            )
            .unwrap(),
            timer_dbus_fetches: register_gauge_vec!(
                "monitord_units_collection_timer_dbus_fetches",
                "Count of timer D-Bus property fetches in the last units collector run",
                &[],
            )
            .unwrap(),
            state_dbus_fetches: register_gauge_vec!(
                "monitord_units_collection_state_dbus_fetches",
                "Count of unit-state D-Bus fetches in the last units collector run",
                &[],
            )
            .unwrap(),
            service_dbus_fetches: register_gauge_vec!(
                "monitord_units_collection_service_dbus_fetches",
                "Count of per-service D-Bus property fetches in the last units collector run",
                &[],
            )
            .unwrap(),
        }
    }
}

impl VersionPromStats {
    pub fn new() -> VersionPromStats {
        VersionPromStats {
            version_major: register_gauge_vec!(
                "monitord_systemd_version_major",
                "Major systemd version number",
                &[],
            )
            .unwrap(),
            version_info: register_gauge_vec!(
                "monitord_systemd_version_info",
                "Systemd version info",
                &["version"],
            )
            .unwrap(),
        }
    }
}

impl BootBlamePromStats {
    pub fn new() -> BootBlamePromStats {
        BootBlamePromStats {
            activation_time_seconds: register_gauge_vec!(
                "monitord_boot_blame_activation_time_seconds",
                "Boot blame activation time in seconds per unit",
                &["unit_name"],
            )
            .unwrap(),
        }
    }
}

impl VerifyPromStats {
    pub fn new() -> VerifyPromStats {
        VerifyPromStats {
            total: register_counter_vec!(
                "monitord_verify_failed_units_total",
                "Total count of units with verification failures",
                &[],
            )
            .unwrap(),
            by_type: register_gauge_vec!(
                "monitord_verify_failed_units_by_type",
                "Count of units with verification failures by unit type",
                &["unit_type"],
            )
            .unwrap(),
            failed_unit_problems: register_gauge_vec!(
                "monitord_verify_failed_unit_problems",
                "Problems systemd-analyze verify found in each failing unit. Units without any have no series",
                &["unit_name"],
            )
            .unwrap(),
        }
    }
}

impl SelfPromStats {
    pub fn new() -> SelfPromStats {
        SelfPromStats {
            cpu_seconds: register_counter_vec!(
                "monitord_self_cpu_seconds_total",
                "CPU time the exporter used by mode: user, system, or children for finished child processes such as systemd-analyze",
                &["mode"],
            )
            .unwrap(),
            cpu_throttled_seconds: register_counter_vec!(
                "monitord_self_cpu_throttled_seconds_total",
                "Time the exporter's cgroup was held back by its CPU quota",
                &[],
            )
            .unwrap(),
            memory_rss_bytes: register_gauge_vec!(
                "monitord_self_memory_rss_bytes",
                "Resident memory of the exporter",
                &[],
            )
            .unwrap(),
            memory_peak_bytes: register_gauge_vec!(
                "monitord_self_memory_peak_bytes",
                "Highest resident memory since the exporter started",
                &[],
            )
            .unwrap(),
            memory_anon_bytes: register_gauge_vec!(
                "monitord_self_memory_anon_bytes",
                "Resident memory of the exporter not backed by files. A leak shows here",
                &[],
            )
            .unwrap(),
            fd_count: register_gauge_vec!(
                "monitord_self_fd_count",
                "Open file descriptors of the exporter",
                &[],
            )
            .unwrap(),
            fd_limit: register_gauge_vec!(
                "monitord_self_fd_limit",
                "Soft limit on open file descriptors. No series when unlimited",
                &[],
            )
            .unwrap(),
            threads: register_gauge_vec!(
                "monitord_self_threads",
                "Threads in the exporter process",
                &[],
            )
            .unwrap(),
            major_faults: register_counter_vec!(
                "monitord_self_major_faults_total",
                "Page faults of the exporter that had to wait for a disk read",
                &[],
            )
            .unwrap(),
            io_read_bytes: register_counter_vec!(
                "monitord_self_io_read_bytes_total",
                "Bytes read from storage, finished child processes included",
                &[],
            )
            .unwrap(),
            io_write_bytes: register_counter_vec!(
                "monitord_self_io_write_bytes_total",
                "Bytes written to storage, finished child processes included",
                &[],
            )
            .unwrap(),
            pressure_seconds: register_counter_vec!(
                "monitord_self_pressure_seconds_total",
                "Time some task in the exporter's cgroup waited for a resource (PSI): cpu, memory or io",
                &["resource"],
            )
            .unwrap(),
        }
    }

    /// Set every metric the kernel had data for. The others, or all of them if
    /// the collector failed, have no series.
    fn populate(&self, stats: Option<&monitord::self_stats::SelfStats>) {
        // monitord reports totals, so counters are reset and set to them
        let counter = |metric: &CounterVec, labels: &[&str], value: Option<f64>| {
            if let Some(value) = value {
                metric.with_label_values(labels).inc_by(value);
            }
        };
        let gauge = |metric: &GaugeVec, value: Option<u64>| {
            metric.reset();
            if let Some(value) = value {
                metric.with_label_values(&[] as &[&str]).set(value as f64);
            }
        };
        let seconds = |usec: Option<u64>| usec.map(|usec| usec as f64 / 1e6);
        let count = |value: Option<u64>| value.map(|value| value as f64);

        self.cpu_seconds.reset();
        for (mode, usec) in [
            ("user", stats.map(|s| s.cpu_user_usec)),
            ("system", stats.map(|s| s.cpu_system_usec)),
            ("children", stats.map(|s| s.cpu_children_usec)),
        ] {
            counter(&self.cpu_seconds, &[mode], seconds(usec));
        }
        self.pressure_seconds.reset();
        for (resource, usec) in [
            ("cpu", stats.and_then(|s| s.cpu_pressure_usec)),
            ("memory", stats.and_then(|s| s.memory_pressure_usec)),
            ("io", stats.and_then(|s| s.io_pressure_usec)),
        ] {
            counter(&self.pressure_seconds, &[resource], seconds(usec));
        }
        for (metric, value) in [
            (
                &self.cpu_throttled_seconds,
                seconds(stats.and_then(|s| s.cpu_throttled_usec)),
            ),
            (&self.major_faults, count(stats.map(|s| s.major_faults))),
            (
                &self.io_read_bytes,
                count(stats.and_then(|s| s.io_read_bytes)),
            ),
            (
                &self.io_write_bytes,
                count(stats.and_then(|s| s.io_write_bytes)),
            ),
        ] {
            metric.reset();
            counter(metric, &[], value);
        }
        gauge(
            &self.memory_rss_bytes,
            stats.and_then(|s| s.memory_rss_bytes),
        );
        gauge(
            &self.memory_peak_bytes,
            stats.and_then(|s| s.memory_peak_bytes),
        );
        gauge(
            &self.memory_anon_bytes,
            stats.and_then(|s| s.memory_anon_bytes),
        );
        gauge(&self.fd_count, stats.map(|s| s.fd_count));
        gauge(&self.fd_limit, stats.and_then(|s| s.fd_limit));
        gauge(&self.threads, stats.map(|s| s.threads));
    }
}

impl MachinePromStats {
    /// Drop every per-machine series so one that vanished stops being exported.
    /// Called before each repopulate.
    pub fn reset_all(&self) {
        self.system_state.reset();
        self.activating_units.reset();
        self.active_units.reset();
        self.automount_units.reset();
        self.device_units.reset();
        self.failed_units.reset();
        self.inactive_units.reset();
        self.jobs_queued.reset();
        self.loaded_units.reset();
        self.masked_units.reset();
        self.mount_units.reset();
        self.not_found_units.reset();
        self.path_units.reset();
        self.scope_units.reset();
        self.service_units.reset();
        self.slice_units.reset();
        self.socket_units.reset();
        self.target_units.reset();
        self.timer_units.reset();
        self.timer_persistent_units.reset();
        self.timer_remain_after_elapse.reset();
        self.total_units.reset();
        self.pid1_cpu_time_kernel.reset();
        self.pid1_cpu_user_kernel.reset();
        self.pid1_fd_count.reset();
        self.pid1_memory_usage_bytes.reset();
        self.pid1_tasks.reset();
        self.networkd_managed_interfaces.reset();
        self.service_active_enter_timestamp.reset();
        self.service_active_exit_timestamp.reset();
        self.service_cpuusage_nsec.reset();
        self.service_inactive_exit_timestamp.reset();
        self.service_ioread_bytes.reset();
        self.service_ioread_operations.reset();
        self.service_memory_available.reset();
        self.service_memory_current.reset();
        self.service_nrestarts.reset();
        self.service_processes.reset();
        self.service_restart_usec.reset();
        self.service_state_change_timestamp.reset();
        self.service_status_errno.reset();
        self.service_tasks_current.reset();
        self.service_timeout_clean_usec.reset();
        self.service_watchdog_usec.reset();
        self.boot_blame_activation_time_seconds.reset();
        self.verify_total.reset();
        self.verify_by_type.reset();
        self.verify_failed_unit_problems.reset();
        self.version_major.reset();
        self.version_info.reset();
        self.timer_accuracy_usec.reset();
        self.timer_fixed_random_delay.reset();
        self.timer_last_trigger_usec.reset();
        self.timer_last_trigger_usec_monotonic.reset();
        self.timer_next_elapse_usec_monotonic.reset();
        self.timer_next_elapse_usec_realtime.reset();
        self.timer_stat_persistent.reset();
        self.timer_randomized_delay_usec.reset();
        self.timer_stat_remain_after_elapse.reset();
        self.timer_service_unit_last_state_change_usec.reset();
        self.timer_service_unit_last_state_change_usec_monotonic
            .reset();
        self.unit_state_active_state.reset();
        self.unit_state_load_state.reset();
        self.unit_state_unhealthy.reset();
        self.unit_state_time_in_state_usecs.reset();
        self.unit_files_generated.reset();
        self.unit_files_transient.reset();
        self.units_collection_list_units_ms.reset();
        self.units_collection_unit_files_ms.reset();
        self.units_collection_per_unit_loop_ms.reset();
        self.units_collection_timer_dbus_fetches.reset();
        self.units_collection_state_dbus_fetches.reset();
        self.units_collection_service_dbus_fetches.reset();
        self.varlink_usage.reset();
    }

    pub fn new() -> MachinePromStats {
        let labels = &["machine_name"];
        let svc_labels = &["machine_name", "service_name"];
        MachinePromStats {
            // This gauge stores the systemd Manager SystemState as a numeric value.
            // See the org.freedesktop.systemd1.Manager.SystemState documentation for
            // the list of possible states and their meanings.
            system_state: register_gauge_vec!(
                "monitord_machine_system_state",
                "Machine systemd system state (numeric; see systemd Manager.SystemState for values)",
                labels,
            )
            .unwrap(),
            activating_units: register_gauge_vec!(
                "monitord_machine_units_activating_units",
                "Machine count of units currently activating (in the process of being started)",
                labels,
            )
            .unwrap(),
            active_units: register_gauge_vec!(
                "monitord_machine_units_active_units",
                "Machine count of active units",
                labels,
            )
            .unwrap(),
            automount_units: register_gauge_vec!(
                "monitord_machine_units_automount_units",
                "Machine count of automount units",
                labels,
            )
            .unwrap(),
            device_units: register_gauge_vec!(
                "monitord_machine_units_device_units",
                "Machine count of device units",
                labels,
            )
            .unwrap(),
            failed_units: register_gauge_vec!(
                "monitord_machine_units_failed_units",
                "Machine count of failed units",
                labels,
            )
            .unwrap(),
            inactive_units: register_gauge_vec!(
                "monitord_machine_units_inactive_units",
                "Machine count of inactive units",
                labels,
            )
            .unwrap(),
            jobs_queued: register_gauge_vec!(
                "monitord_machine_units_jobs_queued",
                "Machine systemd jobs queued",
                labels,
            )
            .unwrap(),
            loaded_units: register_gauge_vec!(
                "monitord_machine_units_loaded_units",
                "Machine count of loaded units",
                labels,
            )
            .unwrap(),
            masked_units: register_gauge_vec!(
                "monitord_machine_units_masked_units",
                "Machine count of masked units",
                labels,
            )
            .unwrap(),
            mount_units: register_gauge_vec!(
                "monitord_machine_units_mount_units",
                "Machine count of mount units",
                labels,
            )
            .unwrap(),
            not_found_units: register_gauge_vec!(
                "monitord_machine_units_not_found_units",
                "Machine count of not found units",
                labels,
            )
            .unwrap(),
            path_units: register_gauge_vec!(
                "monitord_machine_units_path_units",
                "Machine count of path units",
                labels,
            )
            .unwrap(),
            scope_units: register_gauge_vec!(
                "monitord_machine_units_scope_units",
                "Machine count of scope units",
                labels,
            )
            .unwrap(),
            service_units: register_gauge_vec!(
                "monitord_machine_units_service_units",
                "Machine count of service units",
                labels,
            )
            .unwrap(),
            slice_units: register_gauge_vec!(
                "monitord_machine_units_slice_units",
                "Machine count of slice units",
                labels,
            )
            .unwrap(),
            socket_units: register_gauge_vec!(
                "monitord_machine_units_socket_units",
                "Machine count of socket units",
                labels,
            )
            .unwrap(),
            target_units: register_gauge_vec!(
                "monitord_machine_units_target_units",
                "Machine count of target units",
                labels,
            )
            .unwrap(),
            timer_units: register_gauge_vec!(
                "monitord_machine_units_timer_units",
                "Machine count of timer units",
                labels,
            )
            .unwrap(),
            timer_persistent_units: register_gauge_vec!(
                "monitord_machine_units_timer_persistent_units",
                "Machine count of persistent timer units",
                labels,
            )
            .unwrap(),
            timer_remain_after_elapse: register_gauge_vec!(
                "monitord_machine_units_timer_remain_after_elapse",
                "Machine count of remain after elapse timer units",
                labels,
            )
            .unwrap(),
            total_units: register_gauge_vec!(
                "monitord_machine_units_total_units",
                "Machine count of total units",
                labels,
            )
            .unwrap(),
            pid1_cpu_time_kernel: register_gauge_vec!(
                "monitord_machine_pid1_cpu_time_kernel",
                "Machine PID1 CPU kernel time",
                labels,
            )
            .unwrap(),
            pid1_cpu_user_kernel: register_gauge_vec!(
                "monitord_machine_pid1_cpu_user_kernel",
                "Machine PID1 CPU user time",
                labels,
            )
            .unwrap(),
            pid1_fd_count: register_gauge_vec!(
                "monitord_machine_pid1_fd_count",
                "Machine PID1 open file descriptors",
                labels,
            )
            .unwrap(),
            pid1_memory_usage_bytes: register_gauge_vec!(
                "monitord_machine_pid1_memory_usage_bytes",
                "Machine PID1 memory usage in bytes",
                labels,
            )
            .unwrap(),
            pid1_tasks: register_gauge_vec!(
                "monitord_machine_pid1_tasks",
                "Machine PID1 tasks",
                labels,
            )
            .unwrap(),
            networkd_managed_interfaces: register_gauge_vec!(
                "monitord_machine_networkd_managed_interfaces",
                "Machine networkd managed interfaces count",
                labels,
            )
            .unwrap(),
            service_active_enter_timestamp: register_gauge_vec!(
                "monitord_machine_service_active_enter_timestamp",
                "Machine service active enter timestamp",
                svc_labels,
            )
            .unwrap(),
            service_active_exit_timestamp: register_gauge_vec!(
                "monitord_machine_service_active_exit_timestamp",
                "Machine service active exit timestamp",
                svc_labels,
            )
            .unwrap(),
            service_cpuusage_nsec: register_gauge_vec!(
                "monitord_machine_service_cpuusage_nsec",
                "Machine service CPU usage in nanoseconds",
                svc_labels,
            )
            .unwrap(),
            service_inactive_exit_timestamp: register_gauge_vec!(
                "monitord_machine_service_inactive_exit_timestamp",
                "Machine service inactive exit timestamp",
                svc_labels,
            )
            .unwrap(),
            service_ioread_bytes: register_gauge_vec!(
                "monitord_machine_service_ioread_bytes",
                "Machine service IO bytes read",
                svc_labels,
            )
            .unwrap(),
            service_ioread_operations: register_gauge_vec!(
                "monitord_machine_service_ioread_operations",
                "Machine service IO operations",
                svc_labels,
            )
            .unwrap(),
            service_memory_available: register_gauge_vec!(
                "monitord_machine_service_memory_available",
                "Machine service memory available",
                svc_labels,
            )
            .unwrap(),
            service_memory_current: register_gauge_vec!(
                "monitord_machine_service_memory_current",
                "Machine service memory current",
                svc_labels,
            )
            .unwrap(),
            service_nrestarts: register_gauge_vec!(
                "monitord_machine_service_nrestarts",
                "Machine service restart count",
                svc_labels,
            )
            .unwrap(),
            service_processes: register_gauge_vec!(
                "monitord_machine_service_processes",
                "Machine service process count",
                svc_labels,
            )
            .unwrap(),
            service_restart_usec: register_gauge_vec!(
                "monitord_machine_service_restart_usec",
                "Machine service restart time in usecs",
                svc_labels,
            )
            .unwrap(),
            service_state_change_timestamp: register_gauge_vec!(
                "monitord_machine_service_state_change_timestamp",
                "Machine service last state change timestamp",
                svc_labels,
            )
            .unwrap(),
            service_status_errno: register_gauge_vec!(
                "monitord_machine_service_status_errno",
                "Machine service status error number",
                svc_labels,
            )
            .unwrap(),
            service_tasks_current: register_gauge_vec!(
                "monitord_machine_service_tasks_current",
                "Machine service tasks current",
                svc_labels,
            )
            .unwrap(),
            service_timeout_clean_usec: register_gauge_vec!(
                "monitord_machine_service_timeout_clean_usec",
                "Machine service clean timeout usecs",
                svc_labels,
            )
            .unwrap(),
            service_watchdog_usec: register_gauge_vec!(
                "monitord_machine_service_watchdog_usec",
                "Machine service watchdog usecs",
                svc_labels,
            )
            .unwrap(),
            boot_blame_activation_time_seconds: register_gauge_vec!(
                "monitord_machine_boot_blame_activation_time_seconds",
                "Machine boot blame activation time in seconds per unit",
                &["machine_name", "unit_name"],
            )
            .unwrap(),
            verify_total: register_counter_vec!(
                "monitord_machine_verify_failed_units_total",
                "Machine total count of units with verification failures",
                &["machine_name"],
            )
            .unwrap(),
            verify_by_type: register_gauge_vec!(
                "monitord_machine_verify_failed_units_by_type",
                "Machine count of units with verification failures by unit type",
                &["machine_name", "unit_type"],
            )
            .unwrap(),
            verify_failed_unit_problems: register_gauge_vec!(
                "monitord_machine_verify_failed_unit_problems",
                "Problems systemd-analyze verify found in each failing unit of the machine. Units without any have no series",
                &["machine_name", "unit_name"],
            )
            .unwrap(),
            version_major: register_gauge_vec!(
                "monitord_machine_systemd_version_major",
                "Machine major systemd version number",
                labels,
            )
            .unwrap(),
            version_info: register_gauge_vec!(
                "monitord_machine_systemd_version_info",
                "Machine systemd version info",
                &["machine_name", "version"],
            )
            .unwrap(),
            timer_accuracy_usec: register_gauge_vec!(
                "monitord_machine_timer_accuracy_usec",
                "Machine timer accuracy in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_fixed_random_delay: register_gauge_vec!(
                "monitord_machine_timer_fixed_random_delay",
                "Machine timer fixed random delay",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_last_trigger_usec: register_gauge_vec!(
                "monitord_machine_timer_last_trigger_usec",
                "Machine timer last trigger time in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_last_trigger_usec_monotonic: register_gauge_vec!(
                "monitord_machine_timer_last_trigger_usec_monotonic",
                "Machine timer last trigger monotonic time in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_next_elapse_usec_monotonic: register_gauge_vec!(
                "monitord_machine_timer_next_elapse_usec_monotonic",
                "Machine timer next elapse monotonic time in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_next_elapse_usec_realtime: register_gauge_vec!(
                "monitord_machine_timer_next_elapse_usec_realtime",
                "Machine timer next elapse realtime in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_stat_persistent: register_gauge_vec!(
                "monitord_machine_timer_persistent",
                "Machine timer persistent flag",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_randomized_delay_usec: register_gauge_vec!(
                "monitord_machine_timer_randomized_delay_usec",
                "Machine timer randomized delay in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_stat_remain_after_elapse: register_gauge_vec!(
                "monitord_machine_timer_remain_after_elapse",
                "Machine timer remain after elapse flag",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_service_unit_last_state_change_usec: register_gauge_vec!(
                "monitord_machine_timer_service_unit_last_state_change_usec",
                "Machine timer service unit last state change time in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            timer_service_unit_last_state_change_usec_monotonic: register_gauge_vec!(
                "monitord_machine_timer_service_unit_last_state_change_usec_monotonic",
                "Machine timer service unit last state change monotonic time in microseconds",
                &["machine_name", "timer_name"],
            )
            .unwrap(),
            unit_state_active_state: register_gauge_vec!(
                "monitord_machine_unit_state_active_state",
                "Machine per-unit active state (numeric)",
                &["machine_name", "unit_name"],
            )
            .unwrap(),
            unit_state_load_state: register_gauge_vec!(
                "monitord_machine_unit_state_load_state",
                "Machine per-unit load state (numeric)",
                &["machine_name", "unit_name"],
            )
            .unwrap(),
            unit_state_unhealthy: register_gauge_vec!(
                "monitord_machine_unit_state_unhealthy",
                "Machine per-unit unhealthy flag",
                &["machine_name", "unit_name"],
            )
            .unwrap(),
            unit_state_time_in_state_usecs: register_gauge_vec!(
                "monitord_machine_unit_state_time_in_state_usecs",
                "Machine per-unit time in current state in microseconds",
                &["machine_name", "unit_name"],
            )
            .unwrap(),
            unit_files_generated: register_gauge_vec!(
                "monitord_machine_unit_files_generated",
                "Machine count of generated unit files by scope and unit type",
                &["machine_name", "scope", "unit_type"],
            )
            .unwrap(),
            unit_files_transient: register_gauge_vec!(
                "monitord_machine_unit_files_transient",
                "Machine count of transient unit files by scope and unit type",
                &["machine_name", "scope", "unit_type"],
            )
            .unwrap(),
            units_collection_list_units_ms: register_gauge_vec!(
                "monitord_machine_units_collection_list_units_ms",
                "Machine ListUnits D-Bus call time in milliseconds",
                labels,
            )
            .unwrap(),
            units_collection_unit_files_ms: register_gauge_vec!(
                "monitord_machine_units_collection_unit_files_ms",
                "Machine filesystem unit file stats collection time in milliseconds",
                labels,
            )
            .unwrap(),
            units_collection_per_unit_loop_ms: register_gauge_vec!(
                "monitord_machine_units_collection_per_unit_loop_ms",
                "Machine per-unit parse loop time in milliseconds",
                labels,
            )
            .unwrap(),
            units_collection_timer_dbus_fetches: register_gauge_vec!(
                "monitord_machine_units_collection_timer_dbus_fetches",
                "Machine count of timer D-Bus property fetches in the last units collector run",
                labels,
            )
            .unwrap(),
            units_collection_state_dbus_fetches: register_gauge_vec!(
                "monitord_machine_units_collection_state_dbus_fetches",
                "Machine count of unit-state D-Bus fetches in the last units collector run",
                labels,
            )
            .unwrap(),
            units_collection_service_dbus_fetches: register_gauge_vec!(
                "monitord_machine_units_collection_service_dbus_fetches",
                "Machine count of per-service D-Bus property fetches in the last units collector run",
                labels,
            )
            .unwrap(),
            varlink_usage: register_gauge_vec!(
                "monitord_machine_varlink_usage",
                "1 if varlink served this machine's collector on the last run, 0 if it fell back to D-Bus (or files for networkd). Container varlink needs CAP_SYS_ADMIN besides CAP_SYS_PTRACE; without it the machine falls back to D-Bus",
                &["machine_name", "collector"],
            )
            .unwrap(),
        }
    }
}

impl MonitordPromStats {
    pub fn new() -> MonitordPromStats {
        MonitordPromStats {
            networkd: NetworkdStats::new(),
            pid1: Pid1Stats::new(),
            services: ServiceStats::new(),
            system: SystemStats::new(),
            units: UnitStats::new(),
            unit_files: UnitFilesPromStats::new(),
            timers: TimerPromStats::new(),
            unit_states: UnitStatesPromStats::new(),
            dbus: DBusPromStats::new(),
            dbus_users: DBusUserPromStats::new(),
            dbus_peers: DBusPeerPromStats::new(),
            dbus_cgroups: DBusCGroupPromStats::new(),
            version: VersionPromStats::new(),
            machines: MachinePromStats::new(),
            boot_blame: BootBlamePromStats::new(),
            verify: VerifyPromStats::new(),
            security: SecurityPromStats::new(),
            self_stats: SelfPromStats::new(),
            collection: CollectionStats::new(),
            collector_timings: CollectorTimingPromStats::new(),
            units_collection: UnitsCollectionTimingsPromStats::new(),
            varlink_usage: VarlinkUsagePromStats::new(),
            report: ReportPromStats::new(),
        }
    }

    /// Parse monitord structs and set prometheus objects
    pub fn populate(
        &mut self,
        config: &monitord::config::Config,
        monitord_stats: &monitord::MonitordStats,
    ) {
        debug!("Setting prometheus objects ...");
        let no_labels = &[];

        // networkd stats
        if config.networkd.enabled {
            self.networkd
                .managed_interfaces
                .with_label_values(no_labels)
                .set(monitord_stats.networkd.managed_interfaces as f64);

            // networkd stats - set interface stats
            self.networkd.interfaces.reset_all();
            for interface in &monitord_stats.networkd.interfaces_state {
                let labels = &[interface.name.as_str()];
                self.networkd
                    .interfaces
                    .address_state
                    .with_label_values(labels)
                    .set((interface.address_state as i64) as f64);
                self.networkd
                    .interfaces
                    .admin_state
                    .with_label_values(labels)
                    .set((interface.admin_state as i64) as f64);
                self.networkd
                    .interfaces
                    .carrier_state
                    .with_label_values(labels)
                    .set((interface.carrier_state as i64) as f64);
                self.networkd
                    .interfaces
                    .ipv4_address_state
                    .with_label_values(labels)
                    .set((interface.ipv4_address_state as i64) as f64);
                self.networkd
                    .interfaces
                    .ipv6_address_state
                    .with_label_values(labels)
                    .set((interface.ipv6_address_state as i64) as f64);
                self.networkd
                    .interfaces
                    .oper_state
                    .with_label_values(labels)
                    .set((interface.oper_state as i64) as f64);
                self.networkd
                    .interfaces
                    .required_for_online
                    .with_label_values(labels)
                    .set((interface.required_for_online as i64) as f64);
            }
        }

        // Set pid1 stats
        if config.pid1.enabled {
            if let Some(p1s) = &monitord_stats.pid1 {
                self.pid1
                    .pid1_cpu_time_kernel
                    .with_label_values(no_labels)
                    .set(p1s.cpu_time_kernel as f64);
                self.pid1
                    .pid1_cpu_user_kernel
                    .with_label_values(no_labels)
                    .set(p1s.cpu_time_user as f64);
                self.pid1
                    .pid1_fd_count
                    .with_label_values(no_labels)
                    .set(p1s.fd_count as f64);
                self.pid1
                    .pid1_memeory_usage_bytes
                    .with_label_values(no_labels)
                    .set(p1s.memory_usage_bytes as f64);
                self.pid1
                    .pid1_tasks
                    .with_label_values(no_labels)
                    .set(p1s.tasks as f64);
            } else {
                error!("PID 1 stats are enabled but we don't have any set")
            }
        }

        // Set services stats
        self.services.reset_all();
        for (service_name, service_stats) in monitord_stats.units.service_stats.iter() {
            let service_labels = &[service_name.as_str()];
            self.services
                .active_enter_timestamp
                .with_label_values(service_labels)
                .set((service_stats.active_enter_timestamp as i64) as f64);
            self.services
                .active_exit_timestamp
                .with_label_values(service_labels)
                .set((service_stats.active_exit_timestamp as i64) as f64);
            self.services
                .cpuusage_nsec
                .with_label_values(service_labels)
                .set((service_stats.cpuusage_nsec as i64) as f64);
            self.services
                .inactive_exit_timestamp
                .with_label_values(service_labels)
                .set((service_stats.inactive_exit_timestamp as i64) as f64);
            self.services
                .ioread_bytes
                .with_label_values(service_labels)
                .set((service_stats.ioread_bytes as i64) as f64);
            self.services
                .ioread_operations
                .with_label_values(service_labels)
                .set((service_stats.ioread_operations as i64) as f64);
            self.services
                .memory_available
                .with_label_values(service_labels)
                .set((service_stats.memory_available as i64) as f64);
            self.services
                .memory_current
                .with_label_values(service_labels)
                .set((service_stats.memory_current as i64) as f64);
            self.services
                .nrestarts
                .with_label_values(service_labels)
                .set((service_stats.nrestarts as i64) as f64);
            self.services
                .processes
                .with_label_values(service_labels)
                .set((service_stats.processes as i64) as f64);
            self.services
                .restart_usec
                .with_label_values(service_labels)
                .set((service_stats.restart_usec as i64) as f64);
            self.services
                .state_change_timestamp
                .with_label_values(service_labels)
                .set((service_stats.state_change_timestamp as i64) as f64);
            self.services
                .status_errno
                .with_label_values(service_labels)
                .set((service_stats.status_errno as i64) as f64);
            self.services
                .tasks_current
                .with_label_values(service_labels)
                .set((service_stats.tasks_current as i64) as f64);
            self.services
                .timeout_clean_usec
                .with_label_values(service_labels)
                .set((service_stats.timeout_clean_usec as i64) as f64);
            self.services
                .watchdog_usec
                .with_label_values(service_labels)
                .set((service_stats.watchdog_usec as i64) as f64);
        }

        // Set the system state
        if config.system_state.enabled {
            self.system
                .system_state
                .with_label_values(no_labels)
                .set((monitord_stats.system_state as u64) as f64);
        }

        // Set all the unit stats
        self.units
            .activating_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.activating_units as f64);
        self.units
            .active_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.active_units as f64);
        self.units
            .automount_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.automount_units as f64);
        self.units
            .device_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.device_units as f64);
        self.units
            .failed_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.failed_units as f64);
        self.units
            .inactive_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.inactive_units as f64);
        self.units
            .jobs_queued
            .with_label_values(no_labels)
            .set(monitord_stats.units.jobs_queued as f64);
        self.units
            .loaded_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.loaded_units as f64);
        self.units
            .masked_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.masked_units as f64);
        self.units
            .mount_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.mount_units as f64);
        self.units
            .not_found_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.not_found_units as f64);
        self.units
            .path_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.path_units as f64);
        self.units
            .scope_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.scope_units as f64);
        self.units
            .service_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.service_units as f64);
        self.units
            .slice_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.slice_units as f64);
        self.units
            .socket_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.socket_units as f64);
        self.units
            .target_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.target_units as f64);
        self.units
            .timer_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.timer_units as f64);
        self.units
            .timer_persistent_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.timer_persistent_units as f64);
        self.units
            .timer_remain_after_elapse
            .with_label_values(no_labels)
            .set(monitord_stats.units.timer_remain_after_elapse as f64);
        self.units
            .total_units
            .with_label_values(no_labels)
            .set(monitord_stats.units.total_units as f64);
        self.unit_files.generated.reset();
        self.unit_files.transient.reset();
        for (unit_type, count) in monitord_stats.units.unit_files.root.generated.iter() {
            self.unit_files
                .generated
                .with_label_values(&["root", unit_type.as_str()])
                .set(*count as f64);
        }
        for (unit_type, count) in monitord_stats.units.unit_files.root.transient.iter() {
            self.unit_files
                .transient
                .with_label_values(&["root", unit_type.as_str()])
                .set(*count as f64);
        }
        for (unit_type, count) in monitord_stats.units.unit_files.user.generated.iter() {
            self.unit_files
                .generated
                .with_label_values(&["user", unit_type.as_str()])
                .set(*count as f64);
        }
        for (unit_type, count) in monitord_stats.units.unit_files.user.transient.iter() {
            self.unit_files
                .transient
                .with_label_values(&["user", unit_type.as_str()])
                .set(*count as f64);
        }

        // Set timer stats
        if config.timers.enabled {
            self.timers.reset_all();
            for (timer_name, timer_stats) in monitord_stats.units.timer_stats.iter() {
                let labels = &[timer_name.as_str()];
                self.timers
                    .accuracy_usec
                    .with_label_values(labels)
                    .set(timer_stats.accuracy_usec as f64);
                self.timers
                    .fixed_random_delay
                    .with_label_values(labels)
                    .set(timer_stats.fixed_random_delay as u64 as f64);
                self.timers
                    .last_trigger_usec
                    .with_label_values(labels)
                    .set(timer_stats.last_trigger_usec as f64);
                self.timers
                    .last_trigger_usec_monotonic
                    .with_label_values(labels)
                    .set(timer_stats.last_trigger_usec_monotonic as f64);
                self.timers
                    .next_elapse_usec_monotonic
                    .with_label_values(labels)
                    .set(timer_stats.next_elapse_usec_monotonic as f64);
                self.timers
                    .next_elapse_usec_realtime
                    .with_label_values(labels)
                    .set(timer_stats.next_elapse_usec_realtime as f64);
                self.timers
                    .persistent
                    .with_label_values(labels)
                    .set(timer_stats.persistent as u64 as f64);
                self.timers
                    .randomized_delay_usec
                    .with_label_values(labels)
                    .set(timer_stats.randomized_delay_usec as f64);
                self.timers
                    .remain_after_elapse
                    .with_label_values(labels)
                    .set(timer_stats.remain_after_elapse as u64 as f64);
                self.timers
                    .service_unit_last_state_change_usec
                    .with_label_values(labels)
                    .set(timer_stats.service_unit_last_state_change_usec as f64);
                self.timers
                    .service_unit_last_state_change_usec_monotonic
                    .with_label_values(labels)
                    .set(timer_stats.service_unit_last_state_change_usec_monotonic as f64);
            }
        }

        // Set unit states
        if config.units.state_stats {
            self.unit_states.reset_all();
            for (unit_name, unit_state) in monitord_stats.units.unit_states.iter() {
                let labels = &[unit_name.as_str()];
                self.unit_states
                    .active_state
                    .with_label_values(labels)
                    .set((unit_state.active_state as i64) as f64);
                self.unit_states
                    .load_state
                    .with_label_values(labels)
                    .set((unit_state.load_state as i64) as f64);
                self.unit_states
                    .unhealthy
                    .with_label_values(labels)
                    .set(unit_state.unhealthy as u64 as f64);
                self.unit_states
                    .time_in_state_usecs
                    .with_label_values(labels)
                    .set(unit_state.time_in_state_usecs.unwrap_or(0) as f64);
            }
        }

        // Set D-Bus stats
        if config.dbus_stats.enabled {
            self.dbus_cgroups.reset_all();
            self.dbus_users.reset_all();
            self.dbus_peers.reset_all();

            if let Some(dbus) = &monitord_stats.dbus_stats {
                if let Some(v) = dbus.serial {
                    self.dbus.serial.with_label_values(no_labels).set(v as f64);
                }
                if let Some(v) = dbus.active_connections {
                    self.dbus
                        .active_connections
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.incomplete_connections {
                    self.dbus
                        .incomplete_connections
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.bus_names {
                    self.dbus
                        .bus_names
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.peak_bus_names {
                    self.dbus
                        .peak_bus_names
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.peak_bus_names_per_connection {
                    self.dbus
                        .peak_bus_names_per_connection
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.match_rules {
                    self.dbus
                        .match_rules
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.peak_match_rules {
                    self.dbus
                        .peak_match_rules
                        .with_label_values(no_labels)
                        .set(v as f64);
                }
                if let Some(v) = dbus.peak_match_rules_per_connection {
                    self.dbus
                        .peak_match_rules_per_connection
                        .with_label_values(no_labels)
                        .set(v as f64);
                }

                // Set D-Bus user accounting stats
                if let Some(user_accounting) = &dbus.dbus_broker_user_accounting {
                    for (uid, user_stats) in user_accounting.iter() {
                        let uid_str = uid.to_string();
                        let labels = &[uid_str.as_str()];
                        if let Some(bytes) = &user_stats.bytes {
                            self.dbus_users
                                .bytes_cur
                                .with_label_values(labels)
                                .set(bytes.cur as f64);
                            self.dbus_users
                                .bytes_max
                                .with_label_values(labels)
                                .set(bytes.max as f64);
                        }
                        if let Some(fds) = &user_stats.fds {
                            self.dbus_users
                                .fds_cur
                                .with_label_values(labels)
                                .set(fds.cur as f64);
                            self.dbus_users
                                .fds_max
                                .with_label_values(labels)
                                .set(fds.max as f64);
                        }
                        if let Some(matches) = &user_stats.matches {
                            self.dbus_users
                                .matches_cur
                                .with_label_values(labels)
                                .set(matches.cur as f64);
                            self.dbus_users
                                .matches_max
                                .with_label_values(labels)
                                .set(matches.max as f64);
                        }
                        if let Some(objects) = &user_stats.objects {
                            self.dbus_users
                                .objects_cur
                                .with_label_values(labels)
                                .set(objects.cur as f64);
                            self.dbus_users
                                .objects_max
                                .with_label_values(labels)
                                .set(objects.max as f64);
                        }
                    }
                }

                // Set D-Bus peer accounting stats
                if let Some(peer_accounting) = &dbus.dbus_broker_peer_accounting {
                    for (peer_id, peer_stats) in peer_accounting.iter() {
                        let labels = &[peer_id.as_str()];
                        if let Some(v) = peer_stats.name_objects {
                            self.dbus_peers
                                .name_objects
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.matches {
                            self.dbus_peers
                                .matches
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.match_bytes {
                            self.dbus_peers
                                .match_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.reply_objects {
                            self.dbus_peers
                                .reply_objects
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.incoming_bytes {
                            self.dbus_peers
                                .incoming_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.incoming_fds {
                            self.dbus_peers
                                .incoming_fds
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.outgoing_bytes {
                            self.dbus_peers
                                .outgoing_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.outgoing_fds {
                            self.dbus_peers
                                .outgoing_fds
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.activation_request_bytes {
                            self.dbus_peers
                                .activation_request_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = peer_stats.activation_request_fds {
                            self.dbus_peers
                                .activation_request_fds
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                    }
                }

                // Set D-Bus cgroup accounting stats
                if let Some(cgroup_accounting) = &dbus.dbus_broker_cgroup_accounting {
                    for (cgroup_name, cgroup_stats) in cgroup_accounting.iter() {
                        let labels = &[cgroup_name.as_str()];
                        if let Some(v) = cgroup_stats.name_objects {
                            self.dbus_cgroups
                                .name_objects
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.matches {
                            self.dbus_cgroups
                                .matches
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.match_bytes {
                            self.dbus_cgroups
                                .match_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.reply_objects {
                            self.dbus_cgroups
                                .reply_objects
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.incoming_bytes {
                            self.dbus_cgroups
                                .incoming_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.incoming_fds {
                            self.dbus_cgroups
                                .incoming_fds
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.outgoing_bytes {
                            self.dbus_cgroups
                                .outgoing_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.outgoing_fds {
                            self.dbus_cgroups
                                .outgoing_fds
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.activation_request_bytes {
                            self.dbus_cgroups
                                .activation_request_bytes
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                        if let Some(v) = cgroup_stats.activation_request_fds {
                            self.dbus_cgroups
                                .activation_request_fds
                                .with_label_values(labels)
                                .set(v as f64);
                        }
                    }
                }
            }
        }

        // Set version stats - fields are private, parse from Display
        let version_str = monitord_stats.version.to_string();
        let major: f64 = version_major(&version_str);
        self.version
            .version_major
            .with_label_values(no_labels)
            .set(major);
        self.version.version_info.reset();
        self.version
            .version_info
            .with_label_values(&[&version_str])
            .set(1.0);

        // Set which transport served each collector this run. Reset first so
        // a collector that stops reporting (disabled, or a run where it never
        // got to record one) drops its series rather than serving the previous
        // scrape's value -- the present series are meant to be exactly the
        // enabled set.
        self.varlink_usage.usage.reset();
        for (collector, transport) in varlink_usage_fields(&monitord_stats.varlink_usage) {
            if let Some(transport) = transport {
                self.varlink_usage
                    .usage
                    .with_label_values(&[collector])
                    .set(transport.as_u64() as f64);
            }
        }

        // Set machine stats
        if config.machines.enabled {
            self.machines.reset_all();
            for (machine_name, machine_stats) in monitord_stats.machines.iter() {
                let labels = &[machine_name.as_str()];
                self.machines
                    .system_state
                    .with_label_values(labels)
                    .set((machine_stats.system_state as u64) as f64);
                self.machines
                    .activating_units
                    .with_label_values(labels)
                    .set(machine_stats.units.activating_units as f64);
                self.machines
                    .active_units
                    .with_label_values(labels)
                    .set(machine_stats.units.active_units as f64);
                self.machines
                    .automount_units
                    .with_label_values(labels)
                    .set(machine_stats.units.automount_units as f64);
                self.machines
                    .device_units
                    .with_label_values(labels)
                    .set(machine_stats.units.device_units as f64);
                self.machines
                    .failed_units
                    .with_label_values(labels)
                    .set(machine_stats.units.failed_units as f64);
                self.machines
                    .inactive_units
                    .with_label_values(labels)
                    .set(machine_stats.units.inactive_units as f64);
                self.machines
                    .jobs_queued
                    .with_label_values(labels)
                    .set(machine_stats.units.jobs_queued as f64);
                self.machines
                    .loaded_units
                    .with_label_values(labels)
                    .set(machine_stats.units.loaded_units as f64);
                self.machines
                    .masked_units
                    .with_label_values(labels)
                    .set(machine_stats.units.masked_units as f64);
                self.machines
                    .mount_units
                    .with_label_values(labels)
                    .set(machine_stats.units.mount_units as f64);
                self.machines
                    .not_found_units
                    .with_label_values(labels)
                    .set(machine_stats.units.not_found_units as f64);
                self.machines
                    .path_units
                    .with_label_values(labels)
                    .set(machine_stats.units.path_units as f64);
                self.machines
                    .scope_units
                    .with_label_values(labels)
                    .set(machine_stats.units.scope_units as f64);
                self.machines
                    .service_units
                    .with_label_values(labels)
                    .set(machine_stats.units.service_units as f64);
                self.machines
                    .slice_units
                    .with_label_values(labels)
                    .set(machine_stats.units.slice_units as f64);
                self.machines
                    .socket_units
                    .with_label_values(labels)
                    .set(machine_stats.units.socket_units as f64);
                self.machines
                    .target_units
                    .with_label_values(labels)
                    .set(machine_stats.units.target_units as f64);
                self.machines
                    .timer_units
                    .with_label_values(labels)
                    .set(machine_stats.units.timer_units as f64);
                self.machines
                    .timer_persistent_units
                    .with_label_values(labels)
                    .set(machine_stats.units.timer_persistent_units as f64);
                self.machines
                    .timer_remain_after_elapse
                    .with_label_values(labels)
                    .set(machine_stats.units.timer_remain_after_elapse as f64);
                self.machines
                    .total_units
                    .with_label_values(labels)
                    .set(machine_stats.units.total_units as f64);
                self.machines
                    .networkd_managed_interfaces
                    .with_label_values(labels)
                    .set(machine_stats.networkd.managed_interfaces as f64);

                // Machine PID1 stats
                if let Some(p1s) = &machine_stats.pid1 {
                    self.machines
                        .pid1_cpu_time_kernel
                        .with_label_values(labels)
                        .set(p1s.cpu_time_kernel as f64);
                    self.machines
                        .pid1_cpu_user_kernel
                        .with_label_values(labels)
                        .set(p1s.cpu_time_user as f64);
                    self.machines
                        .pid1_fd_count
                        .with_label_values(labels)
                        .set(p1s.fd_count as f64);
                    self.machines
                        .pid1_memory_usage_bytes
                        .with_label_values(labels)
                        .set(p1s.memory_usage_bytes as f64);
                    self.machines
                        .pid1_tasks
                        .with_label_values(labels)
                        .set(p1s.tasks as f64);
                }

                // Machine service stats
                for (svc_name, svc_stats) in machine_stats.units.service_stats.iter() {
                    let svc_labels = &[machine_name.as_str(), svc_name.as_str()];
                    self.machines
                        .service_active_enter_timestamp
                        .with_label_values(svc_labels)
                        .set((svc_stats.active_enter_timestamp as i64) as f64);
                    self.machines
                        .service_active_exit_timestamp
                        .with_label_values(svc_labels)
                        .set((svc_stats.active_exit_timestamp as i64) as f64);
                    self.machines
                        .service_cpuusage_nsec
                        .with_label_values(svc_labels)
                        .set((svc_stats.cpuusage_nsec as i64) as f64);
                    self.machines
                        .service_inactive_exit_timestamp
                        .with_label_values(svc_labels)
                        .set((svc_stats.inactive_exit_timestamp as i64) as f64);
                    self.machines
                        .service_ioread_bytes
                        .with_label_values(svc_labels)
                        .set((svc_stats.ioread_bytes as i64) as f64);
                    self.machines
                        .service_ioread_operations
                        .with_label_values(svc_labels)
                        .set((svc_stats.ioread_operations as i64) as f64);
                    self.machines
                        .service_memory_available
                        .with_label_values(svc_labels)
                        .set((svc_stats.memory_available as i64) as f64);
                    self.machines
                        .service_memory_current
                        .with_label_values(svc_labels)
                        .set((svc_stats.memory_current as i64) as f64);
                    self.machines
                        .service_nrestarts
                        .with_label_values(svc_labels)
                        .set((svc_stats.nrestarts as i64) as f64);
                    self.machines
                        .service_processes
                        .with_label_values(svc_labels)
                        .set((svc_stats.processes as i64) as f64);
                    self.machines
                        .service_restart_usec
                        .with_label_values(svc_labels)
                        .set((svc_stats.restart_usec as i64) as f64);
                    self.machines
                        .service_state_change_timestamp
                        .with_label_values(svc_labels)
                        .set((svc_stats.state_change_timestamp as i64) as f64);
                    self.machines
                        .service_status_errno
                        .with_label_values(svc_labels)
                        .set((svc_stats.status_errno as i64) as f64);
                    self.machines
                        .service_tasks_current
                        .with_label_values(svc_labels)
                        .set((svc_stats.tasks_current as i64) as f64);
                    self.machines
                        .service_timeout_clean_usec
                        .with_label_values(svc_labels)
                        .set((svc_stats.timeout_clean_usec as i64) as f64);
                    self.machines
                        .service_watchdog_usec
                        .with_label_values(svc_labels)
                        .set((svc_stats.watchdog_usec as i64) as f64);
                }

                // Machine boot blame stats
                if config.boot_blame.enabled {
                    if let Some(boot_blame) = &machine_stats.boot_blame {
                        for (unit_name, activation_time) in boot_blame.iter() {
                            let bb_labels = &[machine_name.as_str(), unit_name.as_str()];
                            self.machines
                                .boot_blame_activation_time_seconds
                                .with_label_values(bb_labels)
                                .set(*activation_time);
                        }
                    }
                }

                // Machine verify stats
                if config.verify.enabled {
                    if let Some(verify) = &machine_stats.verify_stats {
                        let c = self.machines.verify_total.with_label_values(labels);
                        c.reset();
                        c.inc_by(verify.total as f64);
                        for (unit_type, count) in verify.by_type.iter() {
                            let vt_labels = &[machine_name.as_str(), unit_type.as_str()];
                            self.machines
                                .verify_by_type
                                .with_label_values(vt_labels)
                                .set(*count as f64);
                        }
                        for (unit_name, problems) in &verify.failing_units {
                            self.machines
                                .verify_failed_unit_problems
                                .with_label_values(&[machine_name.as_str(), unit_name.as_str()])
                                .set(*problems as f64);
                        }
                    }
                }

                // Machine version stats
                let version_str = machine_stats.version.to_string();
                let version_major: f64 = version_major(&version_str);
                self.machines
                    .version_major
                    .with_label_values(labels)
                    .set(version_major);
                self.machines
                    .version_info
                    .with_label_values(&[machine_name.as_str(), version_str.as_str()])
                    .set(1.0);

                // Machine timer stats
                if config.timers.enabled {
                    for (timer_name, timer_stats) in machine_stats.units.timer_stats.iter() {
                        let t_labels = &[machine_name.as_str(), timer_name.as_str()];
                        self.machines
                            .timer_accuracy_usec
                            .with_label_values(t_labels)
                            .set(timer_stats.accuracy_usec as f64);
                        self.machines
                            .timer_fixed_random_delay
                            .with_label_values(t_labels)
                            .set(timer_stats.fixed_random_delay as u64 as f64);
                        self.machines
                            .timer_last_trigger_usec
                            .with_label_values(t_labels)
                            .set(timer_stats.last_trigger_usec as f64);
                        self.machines
                            .timer_last_trigger_usec_monotonic
                            .with_label_values(t_labels)
                            .set(timer_stats.last_trigger_usec_monotonic as f64);
                        self.machines
                            .timer_next_elapse_usec_monotonic
                            .with_label_values(t_labels)
                            .set(timer_stats.next_elapse_usec_monotonic as f64);
                        self.machines
                            .timer_next_elapse_usec_realtime
                            .with_label_values(t_labels)
                            .set(timer_stats.next_elapse_usec_realtime as f64);
                        self.machines
                            .timer_stat_persistent
                            .with_label_values(t_labels)
                            .set(timer_stats.persistent as u64 as f64);
                        self.machines
                            .timer_randomized_delay_usec
                            .with_label_values(t_labels)
                            .set(timer_stats.randomized_delay_usec as f64);
                        self.machines
                            .timer_stat_remain_after_elapse
                            .with_label_values(t_labels)
                            .set(timer_stats.remain_after_elapse as u64 as f64);
                        self.machines
                            .timer_service_unit_last_state_change_usec
                            .with_label_values(t_labels)
                            .set(timer_stats.service_unit_last_state_change_usec as f64);
                        self.machines
                            .timer_service_unit_last_state_change_usec_monotonic
                            .with_label_values(t_labels)
                            .set(timer_stats.service_unit_last_state_change_usec_monotonic as f64);
                    }
                }

                // Machine unit states
                if config.units.state_stats {
                    for (unit_name, unit_state) in machine_stats.units.unit_states.iter() {
                        let u_labels = &[machine_name.as_str(), unit_name.as_str()];
                        self.machines
                            .unit_state_active_state
                            .with_label_values(u_labels)
                            .set((unit_state.active_state as i64) as f64);
                        self.machines
                            .unit_state_load_state
                            .with_label_values(u_labels)
                            .set((unit_state.load_state as i64) as f64);
                        self.machines
                            .unit_state_unhealthy
                            .with_label_values(u_labels)
                            .set(unit_state.unhealthy as u64 as f64);
                        self.machines
                            .unit_state_time_in_state_usecs
                            .with_label_values(u_labels)
                            .set(unit_state.time_in_state_usecs.unwrap_or(0) as f64);
                    }
                }
                for (unit_type, count) in machine_stats.units.unit_files.root.generated.iter() {
                    self.machines
                        .unit_files_generated
                        .with_label_values(&[machine_name.as_str(), "root", unit_type.as_str()])
                        .set(*count as f64);
                }
                for (unit_type, count) in machine_stats.units.unit_files.root.transient.iter() {
                    self.machines
                        .unit_files_transient
                        .with_label_values(&[machine_name.as_str(), "root", unit_type.as_str()])
                        .set(*count as f64);
                }
                for (unit_type, count) in machine_stats.units.unit_files.user.generated.iter() {
                    self.machines
                        .unit_files_generated
                        .with_label_values(&[machine_name.as_str(), "user", unit_type.as_str()])
                        .set(*count as f64);
                }
                for (unit_type, count) in machine_stats.units.unit_files.user.transient.iter() {
                    self.machines
                        .unit_files_transient
                        .with_label_values(&[machine_name.as_str(), "user", unit_type.as_str()])
                        .set(*count as f64);
                }

                // Machine varlink usage
                for (collector, transport) in varlink_usage_fields(&machine_stats.varlink_usage) {
                    if let Some(transport) = transport {
                        self.machines
                            .varlink_usage
                            .with_label_values(&[machine_name.as_str(), collector])
                            .set(transport.as_u64() as f64);
                    }
                }

                // Machine units inner-collection timings
                let m_units_timings = &machine_stats.units.collection_timings;
                self.machines
                    .units_collection_list_units_ms
                    .with_label_values(labels)
                    .set(m_units_timings.list_units_ms);
                self.machines
                    .units_collection_unit_files_ms
                    .with_label_values(labels)
                    .set(m_units_timings.unit_files_ms);
                self.machines
                    .units_collection_per_unit_loop_ms
                    .with_label_values(labels)
                    .set(m_units_timings.per_unit_loop_ms);
                self.machines
                    .units_collection_timer_dbus_fetches
                    .with_label_values(labels)
                    .set(m_units_timings.timer_dbus_fetches as f64);
                self.machines
                    .units_collection_state_dbus_fetches
                    .with_label_values(labels)
                    .set(m_units_timings.state_dbus_fetches as f64);
                self.machines
                    .units_collection_service_dbus_fetches
                    .with_label_values(labels)
                    .set(m_units_timings.service_dbus_fetches as f64);
            }
        }

        // Set boot blame stats
        if config.boot_blame.enabled {
            self.boot_blame.activation_time_seconds.reset();
            if let Some(boot_blame) = &monitord_stats.boot_blame {
                for (unit_name, activation_time) in boot_blame.iter() {
                    self.boot_blame
                        .activation_time_seconds
                        .with_label_values(&[unit_name.as_str()])
                        .set(*activation_time);
                }
            }
        }

        // Set verify stats
        if config.verify.enabled {
            // All, so a failed collector drops them rather than leave stale counts
            self.verify.total.reset();
            self.verify.by_type.reset();
            self.verify.failed_unit_problems.reset();
            if let Some(verify) = &monitord_stats.verify_stats {
                let c = self.verify.total.with_label_values(no_labels);
                c.inc_by(verify.total as f64);
                for (unit_type, count) in verify.by_type.iter() {
                    self.verify
                        .by_type
                        .with_label_values(&[unit_type.as_str()])
                        .set(*count as f64);
                }
                for (unit_name, problems) in &verify.failing_units {
                    self.verify
                        .failed_unit_problems
                        .with_label_values(&[unit_name.as_str()])
                        .set(*problems as f64);
                }
            }
        }

        // Set security exposure scores
        if config.security.enabled {
            self.security
                .populate(monitord_stats.security_stats.as_ref());
        }

        // Set what the exporter itself uses
        if config.self_stats.enabled {
            self.self_stats.populate(monitord_stats.self_stats.as_ref());
        }

        // Set metrics passed through from other systemd-report sources. Reset
        // even if this run has none (the collector failed) so vanished sources
        // and metrics drop out rather than serve stale values.
        if config.report.collect {
            match &monitord_stats.report {
                Some(report) => self.report.populate(report),
                None => self.report.reset_all(),
            }
        }

        // Set stat collection run time
        self.collection
            .stat_collection_run_time_ms
            .with_label_values(no_labels)
            .set(monitord_stats.stat_collection_run_time_ms);

        // Set per-collector timings from the last run
        for ct in monitord_stats.collector_timings.iter() {
            let labels = &[ct.name.as_str()];
            self.collector_timings
                .start_offset_ms
                .with_label_values(labels)
                .set(ct.start_offset_ms);
            self.collector_timings
                .elapsed_ms
                .with_label_values(labels)
                .set(ct.elapsed_ms);
            self.collector_timings
                .success
                .with_label_values(labels)
                .set(ct.success as u64 as f64);
        }

        // Set host units inner-collection timings
        let host_units_timings = &monitord_stats.units.collection_timings;
        self.units_collection
            .list_units_ms
            .with_label_values(no_labels)
            .set(host_units_timings.list_units_ms);
        self.units_collection
            .unit_files_ms
            .with_label_values(no_labels)
            .set(host_units_timings.unit_files_ms);
        self.units_collection
            .per_unit_loop_ms
            .with_label_values(no_labels)
            .set(host_units_timings.per_unit_loop_ms);
        self.units_collection
            .timer_dbus_fetches
            .with_label_values(no_labels)
            .set(host_units_timings.timer_dbus_fetches as f64);
        self.units_collection
            .state_dbus_fetches
            .with_label_values(no_labels)
            .set(host_units_timings.state_dbus_fetches as f64);
        self.units_collection
            .service_dbus_fetches
            .with_label_values(no_labels)
            .set(host_units_timings.service_dbus_fetches as f64);
    }
}

impl Default for MonitordPromStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prometheus_exporter::prometheus;

    /// Label values present for `metric`'s `label` in the default registry.
    fn label_values(metric: &str, label: &str) -> Vec<String> {
        prometheus::gather()
            .iter()
            .filter(|mf| mf.get_name() == metric)
            .flat_map(|mf| mf.get_metric().iter())
            .flat_map(|m| m.get_label().iter())
            .filter(|l| l.get_name() == label)
            .map(|l| l.get_value().to_string())
            .collect()
    }

    /// Values of every `metric` series in the default registry.
    fn values(metric: &str) -> Vec<f64> {
        prometheus::gather()
            .iter()
            .filter(|mf| mf.get_name() == metric)
            .flat_map(|mf| mf.get_metric().iter())
            .map(|m| m.get_gauge().get_value())
            .collect()
    }

    /// Same for counters.
    fn counter_values(metric: &str) -> Vec<f64> {
        prometheus::gather()
            .iter()
            .filter(|mf| mf.get_name() == metric)
            .flat_map(|mf| mf.get_metric().iter())
            .map(|m| m.get_counter().get_value())
            .collect()
    }

    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }

    #[test]
    fn test_version_major() {
        for version in ["261.3-0ubuntu3", "261-1.fc46", "261~rc3-1.fc46", "261"] {
            assert_eq!(version_major(version), 261.0, "{version}");
        }
        assert_eq!(version_major(""), 0.0);
    }

    // One test: the metrics register in the process-wide default registry, so
    // MonitordPromStats::new() can only run once per test binary.
    #[test]
    fn test_vanished_label_values_are_dropped() {
        let mut config = monitord::config::Config::default();
        config.networkd.enabled = true;
        config.units.state_stats = true;
        config.timers.enabled = true;
        config.dbus_stats.enabled = true;
        config.machines.enabled = true;
        config.verify.enabled = true;
        config.boot_blame.enabled = true;
        config.security.enabled = true;
        config.report.collect = true;
        config.self_stats.enabled = true;

        let mut stats = monitord::MonitordStats::default();
        let mut report = monitord::report_collector::ReportStats::new();
        for source in ["io.systemd.Basic", "io.systemd.Gone"] {
            let mut report_source = monitord::report_collector::ReportSource {
                up: true,
                ..Default::default()
            };
            report_source
                .metrics
                .insert("CPUUsage.type_user".to_string(), 42.into());
            report_source
                .metrics
                .insert("KernelVersion".to_string(), "6.12.4".into());
            report_source.metrics.insert(
                "Nested".to_string(),
                serde_json::json!({"a": 1, "b": [2, "x"]}),
            );
            report.insert(source.to_string(), report_source);
        }
        stats.report = Some(report);
        for unit in ["keep.service", "run-p1-i1.service"] {
            stats
                .units
                .unit_states
                .insert(unit.to_string(), monitord::units::UnitStates::default());
            stats
                .units
                .service_stats
                .insert(unit.to_string(), monitord::units::ServiceStats::default());
        }
        for timer in ["keep.timer", "gone.timer"] {
            stats
                .units
                .timer_stats
                .insert(timer.to_string(), monitord::timer::TimerStats::default());
        }
        for name in ["eth0", "veth0"] {
            stats
                .networkd
                .interfaces_state
                .push(monitord::networkd::InterfaceState {
                    name: name.to_string(),
                    ..Default::default()
                });
        }
        let mut dbus = monitord::dbus_stats::DBusStats::default();
        let mut peers = std::collections::HashMap::new();
        let mut users = std::collections::HashMap::new();
        for (uid, peer) in [(0, ":1.1"), (1000, ":1.2")] {
            peers.insert(
                peer.to_string(),
                monitord::dbus_stats::DBusBrokerPeerAccounting {
                    id: peer.to_string(),
                    name_objects: Some(1),
                    ..Default::default()
                },
            );
            users.insert(
                uid,
                monitord::dbus_stats::DBusBrokerUserAccounting {
                    uid,
                    bytes: Some(monitord::dbus_stats::CurMaxPair::default()),
                    ..Default::default()
                },
            );
        }
        dbus.dbus_broker_peer_accounting = Some(peers);
        dbus.dbus_broker_user_accounting = Some(users);
        stats.dbus_stats = Some(dbus);
        let mut verify = monitord::verify::VerifyStats::default();
        verify.by_type.insert("service".to_string(), 1);
        verify.by_type.insert("socket".to_string(), 1);
        verify.failing_units.insert("keep.service".to_string(), 2);
        verify.failing_units.insert("fixed.socket".to_string(), 1);
        stats.verify_stats = Some(verify);
        let service_security = monitord::security::ServiceSecurity {
            exposure: 3.7,
            predicate: monitord::security::SecurityPredicate::OK,
            failed_checks: Some(
                [("PrivateNetwork", 0.5), ("PrivateDevices", 0.2)]
                    .into_iter()
                    .map(|(check, exposure)| (check.to_string(), exposure))
                    .collect(),
            ),
        };
        stats.security_stats = Some(monitord::security::SecurityStats {
            analyzer_version: "261.3".to_string(),
            services: ["keep.service", "gone.service"]
                .into_iter()
                .map(|service| (service.to_string(), service_security.clone()))
                .collect(),
        });
        stats.boot_blame = Some(
            [("slow.service", 2.5), ("slower.service", 4.0)]
                .into_iter()
                .map(|(u, t)| (u.to_string(), t))
                .collect(),
        );
        for machine in ["keep-ct", "gone-ct"] {
            let mut m = monitord::MachineStats::default();
            for unit in ["a.service", "b.service"] {
                m.units
                    .unit_states
                    .insert(unit.to_string(), monitord::units::UnitStates::default());
                m.units
                    .service_stats
                    .insert(unit.to_string(), monitord::units::ServiceStats::default());
            }
            m.boot_blame = Some([("a.service".to_string(), 1.0)].into_iter().collect());
            m.verify_stats = Some(monitord::verify::VerifyStats {
                failing_units: [("a.service".to_string(), 1)].into_iter().collect(),
                ..Default::default()
            });
            stats.machines.insert(machine.to_string(), m);
        }

        let mut prom = MonitordPromStats::new();
        prom.populate(&config, &stats);
        assert_eq!(
            sorted(label_values("monitord_unit_active_state", "unit_name")),
            vec!["keep.service", "run-p1-i1.service"]
        );
        assert_eq!(
            sorted(label_values(
                "monitord_networkd_oper_state",
                "interface_name"
            )),
            vec!["eth0", "veth0"]
        );
        assert_eq!(
            sorted(label_values(
                "monitord_machine_system_state",
                "machine_name"
            )),
            vec!["gone-ct", "keep-ct"]
        );
        // Numeric leaves on the gauge; the strings KernelVersion and Nested.b.1
        // are info series instead
        assert_eq!(
            sorted(label_values("monitord_report_metric", "metric")),
            vec![
                "CPUUsage.type_user",
                "CPUUsage.type_user",
                "Nested.a",
                "Nested.a",
                "Nested.b.0",
                "Nested.b.0",
            ]
        );

        // A transient unit is garbage-collected, a timer, a veth and a
        // container go away, a D-Bus client disconnects, a broken unit file
        // gets fixed, a unit leaves the boot blame list and a service inside
        // the surviving container is removed. A surviving series changes value.
        stats
            .units
            .service_stats
            .get_mut("keep.service")
            .unwrap()
            .nrestarts = 3;
        stats.boot_blame.as_mut().unwrap().remove("slower.service");
        let keep_ct = stats.machines.get_mut("keep-ct").unwrap();
        keep_ct.units.unit_states.remove("b.service");
        keep_ct.units.service_stats.remove("b.service");
        stats.units.unit_states.remove("run-p1-i1.service");
        stats.units.service_stats.remove("run-p1-i1.service");
        stats.units.timer_stats.remove("gone.timer");
        stats.networkd.interfaces_state.retain(|i| i.name == "eth0");
        stats.machines.remove("gone-ct");
        stats.report.as_mut().unwrap().remove("io.systemd.Gone");
        let dbus = stats.dbus_stats.as_mut().unwrap();
        dbus.dbus_broker_peer_accounting
            .as_mut()
            .unwrap()
            .remove(":1.2");
        dbus.dbus_broker_user_accounting
            .as_mut()
            .unwrap()
            .remove(&1000);
        let verify = stats.verify_stats.as_mut().unwrap();
        verify.by_type.remove("socket");
        verify.failing_units.remove("fixed.socket");
        let security = stats.security_stats.as_mut().unwrap();
        security.services.remove("gone.service");
        security
            .services
            .get_mut("keep.service")
            .unwrap()
            .failed_checks
            .as_mut()
            .unwrap()
            .remove("PrivateNetwork");
        security.analyzer_version = "262".to_string();
        prom.populate(&config, &stats);

        for (metric, label, want) in [
            ("monitord_unit_active_state", "unit_name", "keep.service"),
            (
                "monitord_unit_time_in_state_usecs",
                "unit_name",
                "keep.service",
            ),
            ("monitord_service_nrestarts", "service_name", "keep.service"),
            (
                "monitord_timer_last_trigger_usec",
                "timer_name",
                "keep.timer",
            ),
            ("monitord_networkd_oper_state", "interface_name", "eth0"),
            ("monitord_dbus_peer_name_objects", "peer_id", ":1.1"),
            ("monitord_dbus_user_bytes_cur", "uid", "0"),
            (
                "monitord_verify_failed_units_by_type",
                "unit_type",
                "service",
            ),
            (
                "monitord_verify_failed_unit_problems",
                "unit_name",
                "keep.service",
            ),
            (
                "monitord_machine_verify_failed_unit_problems",
                "machine_name",
                "keep-ct",
            ),
            ("monitord_machine_system_state", "machine_name", "keep-ct"),
            (
                "monitord_machine_unit_state_active_state",
                "machine_name",
                "keep-ct",
            ),
            (
                "monitord_machine_unit_state_active_state",
                "unit_name",
                "a.service",
            ),
            (
                "monitord_machine_service_nrestarts",
                "service_name",
                "a.service",
            ),
            (
                "monitord_machine_verify_failed_units_total",
                "machine_name",
                "keep-ct",
            ),
            (
                "monitord_machine_boot_blame_activation_time_seconds",
                "machine_name",
                "keep-ct",
            ),
            (
                "monitord_boot_blame_activation_time_seconds",
                "unit_name",
                "slow.service",
            ),
            ("monitord_report_source_up", "source", "io.systemd.Basic"),
            ("monitord_security_exposure", "service_name", "keep.service"),
            (
                "monitord_security_predicate",
                "service_name",
                "keep.service",
            ),
            (
                "monitord_security_failed_check_exposure",
                "check",
                "PrivateDevices",
            ),
            ("monitord_security_analyzer_info", "version", "262"),
        ] {
            assert_eq!(label_values(metric, label), vec![want], "{metric}");
        }
        assert_eq!(values("monitord_service_nrestarts"), vec![3.0]);
        assert_eq!(
            sorted(label_values("monitord_report_info", "metric")),
            vec!["KernelVersion", "Nested.b.1"]
        );
        assert_eq!(
            sorted(label_values("monitord_report_info", "value")),
            vec!["6.12.4", "x"]
        );
        assert_eq!(values("monitord_report_info"), vec![1.0, 1.0]);
        assert_eq!(
            sorted(label_values("monitord_report_metric", "source")),
            vec!["io.systemd.Basic"; 3]
        );
        assert_eq!(
            sorted(label_values("monitord_report_metric", "metric")),
            vec!["CPUUsage.type_user", "Nested.a", "Nested.b.0"]
        );

        assert_eq!(values("monitord_security_exposure"), vec![3.7]);
        assert_eq!(values("monitord_security_predicate"), vec![3.0]);
        assert_eq!(values("monitord_security_failed_check_exposure"), vec![0.2]);

        // The checks could not be read: the score stays, without stale checks
        stats
            .security_stats
            .as_mut()
            .unwrap()
            .services
            .get_mut("keep.service")
            .unwrap()
            .failed_checks = None;
        prom.populate(&config, &stats);
        assert_eq!(values("monitord_security_exposure"), vec![3.7]);
        assert!(values("monitord_security_failed_check_exposure").is_empty());

        // Totals are set, not added up, and fields without data have no series
        for cpu_user_usec in [1_500_000, 2_000_000] {
            stats.self_stats = Some(monitord::self_stats::SelfStats {
                cpu_user_usec,
                fd_count: 9,
                io_pressure_usec: Some(500_000),
                ..Default::default()
            });
            prom.populate(&config, &stats);
        }
        assert_eq!(
            sorted(label_values("monitord_self_cpu_seconds_total", "mode")),
            vec!["children", "system", "user"]
        );
        assert_eq!(
            counter_values("monitord_self_cpu_seconds_total")
                .iter()
                .sum::<f64>(),
            2.0
        );
        assert_eq!(values("monitord_self_fd_count"), vec![9.0]);
        assert!(values("monitord_self_fd_limit").is_empty());
        assert_eq!(
            label_values("monitord_self_pressure_seconds_total", "resource"),
            vec!["io"]
        );
        assert_eq!(
            counter_values("monitord_self_pressure_seconds_total"),
            vec![0.5]
        );
        stats.self_stats = None;
        prom.populate(&config, &stats);
        assert!(counter_values("monitord_self_cpu_seconds_total").is_empty());
        assert!(values("monitord_self_fd_count").is_empty());

        // The verify collector fails: no counts rather than stale ones
        assert_eq!(values("monitord_verify_failed_units_total").len(), 1);
        stats.verify_stats = None;
        prom.populate(&config, &stats);
        assert!(values("monitord_verify_failed_units_total").is_empty());
        assert!(values("monitord_verify_failed_units_by_type").is_empty());
        assert!(values("monitord_verify_failed_unit_problems").is_empty());

        // The security collector fails: no scores rather than stale ones
        stats.security_stats = None;
        prom.populate(&config, &stats);
        for metric in [
            "monitord_security_exposure",
            "monitord_security_predicate",
            "monitord_security_failed_check_exposure",
            "monitord_security_analyzer_info",
        ] {
            assert_eq!(values(metric), Vec::<f64>::new(), "{metric}");
        }
    }
}
