use crate::probe::HostMemorySnapshot;

/// Dedicated exit code returned when Memory Guard terminates a task
/// (matches standard `128 + SIGKILL` OOM termination convention).
pub const MEMORY_GUARD_EXIT_CODE: i32 = 137;

/// Minimum process-tree memory footprint required before a task can be selected
/// as a host-pressure victim (64 MiB), preventing tiny innocent tasks from being
/// killed due to unrelated OS load.
pub const MIN_TASK_CONTRIBUTION_BYTES: u64 = 64 * 1024 * 1024;

/// Number of consecutive pressure samples (at 2s cadence = 6s) required before
/// the top-ranked victim is terminated under host memory pressure.
pub const HOST_PRESSURE_SUSTAINED_TICKS: u32 = 3;

/// Extra consecutive pressure ticks waited per rank below #1 (at 2s cadence = 4s)
/// so terminating the top consumer can free host RAM before other tasks act.
pub const NON_TOP_VICTIM_GRACE_TICKS: u32 = 2;

const ONE_GIB: u64 = 1024 * 1024 * 1024;

/// Compute the default host available RAM headroom floor: `max(10% of total RAM, 1 GiB)`.
/// Returns `None` if total physical RAM cannot be determined (`0`).
pub fn default_min_free_memory_bytes(total_phys_bytes: u64) -> Option<u64> {
    if total_phys_bytes == 0 {
        return None;
    }
    Some((total_phys_bytes / 10).max(ONE_GIB))
}

/// Compute the default host available RAM headroom required before admitting
/// an additional concurrent task: `max(25% of total RAM, 4 GiB)`.
/// Returns `None` if total physical RAM cannot be determined (`0`).
pub fn default_admission_min_free_memory_bytes(total_phys_bytes: u64) -> Option<u64> {
    if total_phys_bytes == 0 {
        return None;
    }
    Some((total_phys_bytes / 4).max(4 * ONE_GIB))
}

/// Returns `true` when the host has enough available memory headroom to admit
/// an additional concurrent task alongside already-running tasks.
pub fn has_parallel_memory_headroom(
    host: &HostMemorySnapshot,
    min_free_floor: Option<u64>,
) -> bool {
    let Some(guard_floor) = min_free_floor.filter(|&v| v > 0) else {
        return true;
    };
    if host.low_memory_notification {
        return false;
    }
    let admission_floor = default_admission_min_free_memory_bytes(host.total_phys_bytes)
        .map_or(guard_floor, |default_floor| default_floor.max(guard_floor));
    if host.total_phys_bytes > 0 && host.avail_phys_bytes < admission_floor {
        return false;
    }
    let commit_floor = (admission_floor / 2).max(1);
    !(host.total_commit_bytes > 0 && host.avail_commit_bytes < commit_floor)
}

/// Snapshot of an active peer task used for daemonless multi-task victim ranking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskMemoryPeer {
    pub pid: u32,
    pub memory_bytes: u64,
    pub start_time_secs: i64,
}

/// Configuration for [`MemoryGuardEvaluator`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryGuardConfig {
    pub max_memory_bytes: Option<u64>,
    pub min_free_memory_bytes: Option<u64>,
    pub observer: bool,
    pub min_task_contribution_bytes: u64,
    pub sustained_pressure_ticks: u32,
    pub non_top_victim_grace_ticks: u32,
}

impl MemoryGuardConfig {
    pub fn new(
        max_memory_bytes: Option<u64>,
        min_free_memory_bytes: Option<u64>,
        observer: bool,
    ) -> Self {
        Self {
            max_memory_bytes,
            min_free_memory_bytes,
            observer,
            min_task_contribution_bytes: MIN_TASK_CONTRIBUTION_BYTES,
            sustained_pressure_ticks: HOST_PRESSURE_SUSTAINED_TICKS,
            non_top_victim_grace_ticks: NON_TOP_VICTIM_GRACE_TICKS,
        }
    }
}

/// Outcome of a single Memory Guard evaluation tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryGuardDecision {
    Allow,
    TerminatePerTaskCap {
        task_memory_bytes: u64,
        cap_bytes: u64,
    },
    TerminateHostPressure {
        task_memory_bytes: u64,
        avail_phys_bytes: u64,
        min_free_bytes: u64,
        victim_rank: usize,
    },
}

/// Pure, stateful evaluator for per-task memory caps and dynamic host-pressure
/// victim selection across daemonless concurrent tasks.
pub struct MemoryGuardEvaluator {
    config: MemoryGuardConfig,
    pressure_ticks: u32,
}

impl MemoryGuardEvaluator {
    pub fn new(config: MemoryGuardConfig) -> Self {
        Self {
            config,
            pressure_ticks: 0,
        }
    }

    /// Evaluate whether the current task (`my_pid`) should continue or terminate.
    pub fn evaluate(
        &mut self,
        my_pid: u32,
        my_memory_bytes: u64,
        my_start_time_secs: i64,
        host: &HostMemorySnapshot,
        peers: &[TaskMemoryPeer],
    ) -> MemoryGuardDecision {
        // 1. Explicit per-task cap applies to all tasks (including observers).
        if let Some(cap_bytes) = self.config.max_memory_bytes
            && cap_bytes > 0
            && my_memory_bytes > cap_bytes
        {
            return MemoryGuardDecision::TerminatePerTaskCap {
                task_memory_bytes: my_memory_bytes,
                cap_bytes,
            };
        }

        // 2. Observer tasks are exempt from the dynamic host-pressure watchdog.
        if self.config.observer {
            self.pressure_ticks = 0;
            return MemoryGuardDecision::Allow;
        }

        // 3. Dynamic host-pressure guard.
        let Some(min_free_bytes) = self.config.min_free_memory_bytes.filter(|&v| v > 0) else {
            self.pressure_ticks = 0;
            return MemoryGuardDecision::Allow;
        };

        if !is_host_under_memory_pressure(host, min_free_bytes) {
            self.pressure_ticks = 0;
            return MemoryGuardDecision::Allow;
        }

        self.pressure_ticks = self.pressure_ticks.saturating_add(1);

        // 4. Tiny-task immunity floor: do not kill lightweight tasks for external OS load.
        if my_memory_bytes < self.config.min_task_contribution_bytes {
            return MemoryGuardDecision::Allow;
        }

        // 5. Require sustained pressure to filter transient spikes.
        if self.pressure_ticks < self.config.sustained_pressure_ticks {
            return MemoryGuardDecision::Allow;
        }

        // 6. Rank eligible active tasks by highest memory usage, newest start time, highest PID.
        let mut candidates: Vec<TaskMemoryPeer> = peers
            .iter()
            .copied()
            .filter(|p| {
                p.pid != my_pid && p.memory_bytes >= self.config.min_task_contribution_bytes
            })
            .collect();
        candidates.push(TaskMemoryPeer {
            pid: my_pid,
            memory_bytes: my_memory_bytes,
            start_time_secs: my_start_time_secs,
        });

        candidates.sort_by(|a, b| {
            b.memory_bytes
                .cmp(&a.memory_bytes)
                .then_with(|| b.start_time_secs.cmp(&a.start_time_secs))
                .then_with(|| b.pid.cmp(&a.pid))
        });

        let rank = candidates.iter().position(|c| c.pid == my_pid).unwrap_or(0);

        let required_ticks = self.config.sustained_pressure_ticks.saturating_add(
            self.config
                .non_top_victim_grace_ticks
                .saturating_mul(rank as u32),
        );

        if self.pressure_ticks >= required_ticks {
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: my_memory_bytes,
                avail_phys_bytes: host.avail_phys_bytes,
                min_free_bytes,
                victim_rank: rank + 1,
            }
        } else {
            MemoryGuardDecision::Allow
        }
    }
}

/// Returns `true` when the host is experiencing physical RAM scarcity, critical
/// commit exhaustion, or an OS low-memory notification.
pub fn is_host_under_memory_pressure(host: &HostMemorySnapshot, min_free_bytes: u64) -> bool {
    if host.low_memory_notification {
        return true;
    }
    if host.total_phys_bytes > 0 && host.avail_phys_bytes < min_free_bytes {
        return true;
    }
    let commit_floor = (min_free_bytes / 2).max(1);
    host.total_commit_bytes > 0 && host.avail_commit_bytes < commit_floor
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * MIB;

    fn healthy_host() -> HostMemorySnapshot {
        HostMemorySnapshot {
            total_phys_bytes: 16 * GIB,
            avail_phys_bytes: 8 * GIB,
            total_commit_bytes: 20 * GIB,
            avail_commit_bytes: 10 * GIB,
            low_memory_notification: false,
            psi_some_avg10: Some(0.0),
            psi_full_avg10: Some(0.0),
        }
    }

    fn pressured_host() -> HostMemorySnapshot {
        HostMemorySnapshot {
            total_phys_bytes: 16 * GIB,
            avail_phys_bytes: 512 * MIB,
            total_commit_bytes: 20 * GIB,
            avail_commit_bytes: 4 * GIB,
            low_memory_notification: false,
            psi_some_avg10: Some(25.0),
            psi_full_avg10: Some(5.0),
        }
    }

    #[test]
    fn default_min_free_memory_scales_with_ram_and_floors_at_1_gib() {
        assert_eq!(default_min_free_memory_bytes(0), None);
        assert_eq!(default_min_free_memory_bytes(4 * GIB), Some(GIB));
        assert_eq!(default_min_free_memory_bytes(8 * GIB), Some(GIB));
        assert_eq!(
            default_min_free_memory_bytes(16 * GIB),
            Some((16 * GIB) / 10)
        );
        assert_eq!(
            default_min_free_memory_bytes(64 * GIB),
            Some((64 * GIB) / 10)
        );
    }

    #[test]
    fn parallel_memory_headroom_scales_and_gates_admission() {
        assert_eq!(default_admission_min_free_memory_bytes(0), None);
        assert_eq!(
            default_admission_min_free_memory_bytes(8 * GIB),
            Some(4 * GIB)
        );
        assert_eq!(
            default_admission_min_free_memory_bytes(16 * GIB),
            Some(4 * GIB)
        );
        assert_eq!(
            default_admission_min_free_memory_bytes(32 * GIB),
            Some(8 * GIB)
        );

        let mut host_32g = HostMemorySnapshot {
            total_phys_bytes: 32 * GIB,
            avail_phys_bytes: 10 * GIB,
            total_commit_bytes: 40 * GIB,
            avail_commit_bytes: 12 * GIB,
            low_memory_notification: false,
            psi_some_avg10: None,
            psi_full_avg10: None,
        };
        let guard_floor = default_min_free_memory_bytes(32 * GIB);
        assert!(has_parallel_memory_headroom(&host_32g, guard_floor));

        // Below 25% (8 GiB) admission floor -> defer parallel admission.
        host_32g.avail_phys_bytes = 6 * GIB;
        assert!(!has_parallel_memory_headroom(&host_32g, guard_floor));

        // Disabling Memory Guard opts out of the admission gate.
        assert!(has_parallel_memory_headroom(&host_32g, None));
        assert!(has_parallel_memory_headroom(&host_32g, Some(0)));

        // OS low-memory notification blocks parallel admission even with ample avail RAM.
        host_32g.avail_phys_bytes = 12 * GIB;
        host_32g.low_memory_notification = true;
        assert!(!has_parallel_memory_headroom(&host_32g, guard_floor));
    }

    #[test]
    fn per_task_cap_terminates_immediately_including_observers() {
        let cfg = MemoryGuardConfig::new(Some(100 * MIB), Some(2 * GIB), true);
        let mut eval = MemoryGuardEvaluator::new(cfg);
        let host = healthy_host();

        assert_eq!(
            eval.evaluate(10, 99 * MIB, 1000, &host, &[]),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(10, 101 * MIB, 1000, &host, &[]),
            MemoryGuardDecision::TerminatePerTaskCap {
                task_memory_bytes: 101 * MIB,
                cap_bytes: 100 * MIB,
            }
        );
    }

    #[test]
    fn host_pressure_requires_sustained_hysteresis_and_resets_on_recovery() {
        let cfg = MemoryGuardConfig::new(None, Some(GIB), false);
        let mut eval = MemoryGuardEvaluator::new(cfg);
        let low = pressured_host();
        let ok = healthy_host();

        // 2 ticks under pressure, then recover -> counter resets.
        assert_eq!(
            eval.evaluate(10, 256 * MIB, 1000, &low, &[]),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(10, 256 * MIB, 1000, &low, &[]),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(10, 256 * MIB, 1000, &ok, &[]),
            MemoryGuardDecision::Allow
        );

        // Now sustain 3 consecutive ticks -> terminates on tick 3.
        assert_eq!(
            eval.evaluate(10, 256 * MIB, 1000, &low, &[]),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(10, 256 * MIB, 1000, &low, &[]),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(10, 256 * MIB, 1000, &low, &[]),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 256 * MIB,
                avail_phys_bytes: 512 * MIB,
                min_free_bytes: GIB,
                victim_rank: 1,
            }
        );
    }

    #[test]
    fn tiny_task_immunity_protects_small_processes_under_host_pressure() {
        let cfg = MemoryGuardConfig::new(None, Some(GIB), false);
        let mut eval = MemoryGuardEvaluator::new(cfg);
        let low = pressured_host();

        for _ in 0..10 {
            assert_eq!(
                eval.evaluate(10, 16 * MIB, 1000, &low, &[]),
                MemoryGuardDecision::Allow
            );
        }
    }

    #[test]
    fn observer_is_exempt_from_host_pressure_watchdog() {
        let cfg = MemoryGuardConfig::new(None, Some(GIB), true);
        let mut eval = MemoryGuardEvaluator::new(cfg);
        let low = pressured_host();

        for _ in 0..10 {
            assert_eq!(
                eval.evaluate(10, 2 * GIB, 1000, &low, &[]),
                MemoryGuardDecision::Allow
            );
        }
    }

    #[test]
    fn multi_task_victim_selection_ranks_largest_then_newest_with_grace_window() {
        let cfg = MemoryGuardConfig::new(None, Some(GIB), false);
        let low = pressured_host();

        // 3 concurrent tasks:
        // - PID 101: 2 GiB, started at t=100 (rank #2: tied memory with 102, older)
        // - PID 102: 2 GiB, started at t=200 (rank #1: tied memory with 101, newer)
        // - PID 103: 512 MiB, started at t=300 (rank #3: smaller memory)
        let peers = [
            TaskMemoryPeer {
                pid: 101,
                memory_bytes: 2 * GIB,
                start_time_secs: 100,
            },
            TaskMemoryPeer {
                pid: 102,
                memory_bytes: 2 * GIB,
                start_time_secs: 200,
            },
            TaskMemoryPeer {
                pid: 103,
                memory_bytes: 512 * MIB,
                start_time_secs: 300,
            },
        ];

        let mut eval_101 = MemoryGuardEvaluator::new(cfg);
        let mut eval_102 = MemoryGuardEvaluator::new(cfg);
        let mut eval_103 = MemoryGuardEvaluator::new(cfg);

        // Ticks 1 & 2: nobody terminates yet.
        for _ in 0..2 {
            assert_eq!(
                eval_101.evaluate(101, 2 * GIB, 100, &low, &peers),
                MemoryGuardDecision::Allow
            );
            assert_eq!(
                eval_102.evaluate(102, 2 * GIB, 200, &low, &peers),
                MemoryGuardDecision::Allow
            );
            assert_eq!(
                eval_103.evaluate(103, 512 * MIB, 300, &low, &peers),
                MemoryGuardDecision::Allow
            );
        }

        // Tick 3: only rank #1 (PID 102) terminates; #2 and #3 wait their grace window.
        assert_eq!(
            eval_102.evaluate(102, 2 * GIB, 200, &low, &peers),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 512 * MIB,
                min_free_bytes: GIB,
                victim_rank: 1,
            }
        );
        assert_eq!(
            eval_101.evaluate(101, 2 * GIB, 100, &low, &peers),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval_103.evaluate(103, 512 * MIB, 300, &low, &peers),
            MemoryGuardDecision::Allow
        );

        // Tick 4: rank #2 still in grace window (needs 3 + 2 = 5 ticks if #1 didn't exit).
        assert_eq!(
            eval_101.evaluate(101, 2 * GIB, 100, &low, &peers),
            MemoryGuardDecision::Allow
        );
        // Tick 5: rank #2 now terminates if pressure persisted and #1 still listed.
        assert_eq!(
            eval_101.evaluate(101, 2 * GIB, 100, &low, &peers),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 512 * MIB,
                min_free_bytes: GIB,
                victim_rank: 2,
            }
        );
    }

    #[test]
    fn commit_exhaustion_and_low_memory_notification_trigger_pressure() {
        let mut commit_low = healthy_host();
        commit_low.avail_commit_bytes = 256 * MIB;
        assert!(is_host_under_memory_pressure(&commit_low, GIB));

        let mut win_low = healthy_host();
        win_low.low_memory_notification = true;
        assert!(is_host_under_memory_pressure(&win_low, GIB));

        assert!(!is_host_under_memory_pressure(&healthy_host(), GIB));
    }
}
