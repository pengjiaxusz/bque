use crate::probe::HostMemorySnapshot;
use std::time::{Duration, Instant};

pub const MEMORY_GUARD_EXIT_CODE: i32 = 137;

pub const MIN_TASK_CONTRIBUTION_BYTES: u64 = 64 * 1024 * 1024;

const ONE_MIB: u64 = 1024 * 1024;
const ONE_GIB: u64 = 1024 * ONE_MIB;

pub const SOFT_AVAIL_PHYS_FLOOR_BYTES: u64 = 1024 * ONE_MIB;

pub const WARN_AVAIL_PHYS_FLOOR_BYTES: u64 = 512 * ONE_MIB;

pub const CRITICAL_AVAIL_PHYS_FLOOR_BYTES: u64 = 256 * ONE_MIB;

pub const WARN_AVAIL_COMMIT_FLOOR_BYTES: u64 = 512 * ONE_MIB;

pub const CRITICAL_AVAIL_COMMIT_FLOOR_BYTES: u64 = 256 * ONE_MIB;

pub const PARALLEL_ADMISSION_MIN_AVAIL_PHYS_BYTES: u64 = 2 * ONE_GIB;

pub const PARALLEL_ADMISSION_MIN_AVAIL_COMMIT_BYTES: u64 = ONE_GIB;

pub const PSI_SOFT_SOME_AVG10_PCT: f64 = 2.0;
pub const PSI_SOFT_SOME_DELTA_PCT: f64 = 10.0;
pub const PSI_WARN_SOME_AVG10_PCT: f64 = 5.0;
pub const PSI_WARN_SOME_DELTA_PCT: f64 = 25.0;
pub const PSI_CRITICAL_SOME_AVG10_PCT: f64 = 15.0;
pub const PSI_CRITICAL_FULL_AVG10_PCT: f64 = 2.0;
pub const PSI_CRITICAL_FULL_DELTA_PCT: f64 = 15.0;

pub const WARN_SUSTAINED_DURATION: Duration = Duration::from_secs(2);

pub const CRITICAL_SUSTAINED_DURATION: Duration = Duration::from_secs(1);

pub const FREEZE_GRACE_DURATION: Duration = Duration::from_secs(8);

pub const NON_TOP_VICTIM_GRACE_DURATION: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum MemoryPressureLevel {
    #[default]
    Normal,
    Soft,
    Warn,
    Critical,
}

impl std::fmt::Display for MemoryPressureLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryPressureLevel::Normal => write!(f, "normal"),
            MemoryPressureLevel::Soft => write!(f, "soft"),
            MemoryPressureLevel::Warn => write!(f, "warn"),
            MemoryPressureLevel::Critical => write!(f, "critical"),
        }
    }
}

pub fn default_min_free_memory_bytes(total_phys_bytes: u64) -> Option<u64> {
    if total_phys_bytes == 0 {
        return None;
    }
    Some(WARN_AVAIL_PHYS_FLOOR_BYTES)
}

pub fn evaluate_host_memory_pressure(
    host: &HostMemorySnapshot,
    config: &MemoryGuardConfig,
) -> MemoryPressureLevel {
    let Some(min_free_bytes) = config.min_free_memory_bytes.filter(|&v| v > 0) else {
        return MemoryPressureLevel::Normal;
    };

    let warn_phys_floor = min_free_bytes;
    let soft_phys_floor = SOFT_AVAIL_PHYS_FLOOR_BYTES.max(warn_phys_floor);
    let crit_phys_floor = CRITICAL_AVAIL_PHYS_FLOOR_BYTES.min(warn_phys_floor);

    let mut level = MemoryPressureLevel::Normal;

    if host.total_phys_bytes > 0 {
        if host.avail_phys_bytes <= crit_phys_floor {
            level = level.max(MemoryPressureLevel::Critical);
        } else if host.avail_phys_bytes <= warn_phys_floor {
            level = level.max(MemoryPressureLevel::Warn);
        } else if host.avail_phys_bytes <= soft_phys_floor {
            level = level.max(MemoryPressureLevel::Soft);
        }
    }

    if host.total_commit_bytes > 0 {
        if host.avail_commit_bytes <= CRITICAL_AVAIL_COMMIT_FLOOR_BYTES {
            level = level.max(MemoryPressureLevel::Critical);
        } else if host.avail_commit_bytes <= WARN_AVAIL_COMMIT_FLOOR_BYTES {
            level = level.max(MemoryPressureLevel::Warn);
        }
    }

    let some_avg10 = host.psi_some_avg10.unwrap_or(0.0);
    let full_avg10 = host.psi_full_avg10.unwrap_or(0.0);
    let some_delta = host.psi_some_delta_pct.unwrap_or(0.0);
    let full_delta = host.psi_full_delta_pct.unwrap_or(0.0);

    if some_avg10 >= PSI_CRITICAL_SOME_AVG10_PCT
        || full_avg10 >= PSI_CRITICAL_FULL_AVG10_PCT
        || full_delta >= PSI_CRITICAL_FULL_DELTA_PCT
    {
        level = level.max(MemoryPressureLevel::Critical);
    } else if some_avg10 >= PSI_WARN_SOME_AVG10_PCT || some_delta >= PSI_WARN_SOME_DELTA_PCT {
        level = level.max(MemoryPressureLevel::Warn);
    } else if some_avg10 >= PSI_SOFT_SOME_AVG10_PCT || some_delta >= PSI_SOFT_SOME_DELTA_PCT {
        level = level.max(MemoryPressureLevel::Soft);
    }

    if host.low_memory_notification {
        let win_level = if host.total_phys_bytes > 0
            && host.avail_phys_bytes <= CRITICAL_AVAIL_PHYS_FLOOR_BYTES
        {
            MemoryPressureLevel::Critical
        } else {
            MemoryPressureLevel::Warn
        };
        level = level.max(win_level);
    }

    level
}

pub fn has_parallel_memory_headroom(
    host: &HostMemorySnapshot,
    min_free_floor: Option<u64>,
) -> bool {
    let Some(guard_floor) = min_free_floor.filter(|&v| v > 0) else {
        return true;
    };

    let cfg = MemoryGuardConfig::new(None, Some(guard_floor), false);
    if evaluate_host_memory_pressure(host, &cfg) != MemoryPressureLevel::Normal {
        return false;
    }

    let phys_floor = guard_floor.max(PARALLEL_ADMISSION_MIN_AVAIL_PHYS_BYTES);
    if host.total_phys_bytes > 0 && host.avail_phys_bytes < phys_floor {
        return false;
    }

    !(host.total_commit_bytes > 0
        && host.avail_commit_bytes < PARALLEL_ADMISSION_MIN_AVAIL_COMMIT_BYTES)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskMemoryPeer {
    pub pid: u32,
    pub memory_bytes: u64,
    pub start_time_secs: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryGuardConfig {
    pub max_memory_bytes: Option<u64>,
    pub min_free_memory_bytes: Option<u64>,
    pub observer: bool,
    pub min_task_contribution_bytes: u64,
    pub warn_sustained_duration: Duration,
    pub critical_sustained_duration: Duration,
    pub freeze_grace_duration: Duration,
    pub non_top_victim_grace_duration: Duration,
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
            warn_sustained_duration: WARN_SUSTAINED_DURATION,
            critical_sustained_duration: CRITICAL_SUSTAINED_DURATION,
            freeze_grace_duration: FREEZE_GRACE_DURATION,
            non_top_victim_grace_duration: NON_TOP_VICTIM_GRACE_DURATION,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryGuardDecision {
    Allow,
    AutoFreezeHostPressure {
        task_memory_bytes: u64,
        avail_phys_bytes: u64,
        min_free_bytes: u64,
        victim_rank: usize,
        pressure: MemoryPressureLevel,
    },
    AutoThawHostPressure,
    TerminatePerTaskCap {
        task_memory_bytes: u64,
        cap_bytes: u64,
    },
    TerminateHostPressure {
        task_memory_bytes: u64,
        avail_phys_bytes: u64,
        min_free_bytes: u64,
        victim_rank: usize,
        pressure: MemoryPressureLevel,
    },
}

pub struct MemoryGuardEvaluator {
    config: MemoryGuardConfig,
    warn_since: Option<Instant>,
    critical_since: Option<Instant>,
    auto_frozen_since: Option<Instant>,
}

impl MemoryGuardEvaluator {
    pub fn new(config: MemoryGuardConfig) -> Self {
        Self {
            config,
            warn_since: None,
            critical_since: None,
            auto_frozen_since: None,
        }
    }

    fn reset_timers(&mut self) {
        self.warn_since = None;
        self.critical_since = None;
        self.auto_frozen_since = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn evaluate(
        &mut self,
        my_pid: u32,
        my_memory_bytes: u64,
        my_start_time_secs: i64,
        host: &HostMemorySnapshot,
        peers: &[TaskMemoryPeer],
        now: Instant,
        is_memory_frozen: bool,
    ) -> MemoryGuardDecision {
        if let Some(cap_bytes) = self.config.max_memory_bytes
            && cap_bytes > 0
            && my_memory_bytes > cap_bytes
        {
            return MemoryGuardDecision::TerminatePerTaskCap {
                task_memory_bytes: my_memory_bytes,
                cap_bytes,
            };
        }

        if self.config.observer {
            self.reset_timers();
            return if is_memory_frozen {
                MemoryGuardDecision::AutoThawHostPressure
            } else {
                MemoryGuardDecision::Allow
            };
        }

        let Some(min_free_bytes) = self.config.min_free_memory_bytes.filter(|&v| v > 0) else {
            self.reset_timers();
            return if is_memory_frozen {
                MemoryGuardDecision::AutoThawHostPressure
            } else {
                MemoryGuardDecision::Allow
            };
        };

        let pressure = evaluate_host_memory_pressure(host, &self.config);

        match pressure {
            MemoryPressureLevel::Normal => {
                self.reset_timers();
                return if is_memory_frozen {
                    MemoryGuardDecision::AutoThawHostPressure
                } else {
                    MemoryGuardDecision::Allow
                };
            }
            MemoryPressureLevel::Soft => {
                self.warn_since = None;
                self.critical_since = None;
                if is_memory_frozen {
                    let has_eligible_peer = peers.iter().any(|p| {
                        p.pid != my_pid && p.memory_bytes >= self.config.min_task_contribution_bytes
                    });
                    let frozen_start = *self.auto_frozen_since.get_or_insert(now);
                    let grace_elapsed = now.saturating_duration_since(frozen_start)
                        >= self.config.freeze_grace_duration;
                    if !has_eligible_peer || grace_elapsed {
                        self.auto_frozen_since = None;
                        return MemoryGuardDecision::AutoThawHostPressure;
                    }
                }
                return MemoryGuardDecision::Allow;
            }
            MemoryPressureLevel::Warn | MemoryPressureLevel::Critical => {}
        }

        let warn_start = *self.warn_since.get_or_insert(now);
        let crit_start = if pressure == MemoryPressureLevel::Critical {
            Some(*self.critical_since.get_or_insert(now))
        } else {
            self.critical_since = None;
            None
        };

        if my_memory_bytes < self.config.min_task_contribution_bytes {
            if is_memory_frozen {
                self.auto_frozen_since = None;
                return MemoryGuardDecision::AutoThawHostPressure;
            }
            return MemoryGuardDecision::Allow;
        }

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

        let eligible_count = candidates.len();
        let rank = candidates.iter().position(|c| c.pid == my_pid).unwrap_or(0);
        let rank_grace = self
            .config
            .non_top_victim_grace_duration
            .saturating_mul(rank as u32);

        if is_memory_frozen {
            let frozen_start = *self.auto_frozen_since.get_or_insert(now);
            if let Some(cs) = crit_start
                && now.saturating_duration_since(cs)
                    >= self
                        .config
                        .critical_sustained_duration
                        .saturating_add(rank_grace)
            {
                return MemoryGuardDecision::TerminateHostPressure {
                    task_memory_bytes: my_memory_bytes,
                    avail_phys_bytes: host.avail_phys_bytes,
                    min_free_bytes,
                    victim_rank: rank + 1,
                    pressure,
                };
            }

            if now.saturating_duration_since(frozen_start) >= self.config.freeze_grace_duration {
                return MemoryGuardDecision::TerminateHostPressure {
                    task_memory_bytes: my_memory_bytes,
                    avail_phys_bytes: host.avail_phys_bytes,
                    min_free_bytes,
                    victim_rank: rank + 1,
                    pressure,
                };
            }

            return MemoryGuardDecision::Allow;
        }

        self.auto_frozen_since = None;

        if let Some(cs) = crit_start {
            let required = self
                .config
                .critical_sustained_duration
                .saturating_add(rank_grace);
            if now.saturating_duration_since(cs) >= required {
                return MemoryGuardDecision::TerminateHostPressure {
                    task_memory_bytes: my_memory_bytes,
                    avail_phys_bytes: host.avail_phys_bytes,
                    min_free_bytes,
                    victim_rank: rank + 1,
                    pressure,
                };
            }
            return MemoryGuardDecision::Allow;
        }

        let warn_elapsed = now.saturating_duration_since(warn_start);
        if eligible_count >= 2 {
            if rank == 0 && warn_elapsed >= self.config.warn_sustained_duration {
                self.auto_frozen_since = Some(now);
                return MemoryGuardDecision::AutoFreezeHostPressure {
                    task_memory_bytes: my_memory_bytes,
                    avail_phys_bytes: host.avail_phys_bytes,
                    min_free_bytes,
                    victim_rank: 1,
                    pressure,
                };
            }
            let lower_required = self
                .config
                .warn_sustained_duration
                .saturating_add(self.config.freeze_grace_duration)
                .saturating_add(rank_grace);
            if rank > 0 && warn_elapsed >= lower_required {
                return MemoryGuardDecision::TerminateHostPressure {
                    task_memory_bytes: my_memory_bytes,
                    avail_phys_bytes: host.avail_phys_bytes,
                    min_free_bytes,
                    victim_rank: rank + 1,
                    pressure,
                };
            }
            MemoryGuardDecision::Allow
        } else {
            let required = self
                .config
                .warn_sustained_duration
                .saturating_add(rank_grace);
            if warn_elapsed >= required {
                MemoryGuardDecision::TerminateHostPressure {
                    task_memory_bytes: my_memory_bytes,
                    avail_phys_bytes: host.avail_phys_bytes,
                    min_free_bytes,
                    victim_rank: rank + 1,
                    pressure,
                }
            } else {
                MemoryGuardDecision::Allow
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * MIB;

    fn default_cfg() -> MemoryGuardConfig {
        MemoryGuardConfig::new(None, Some(WARN_AVAIL_PHYS_FLOOR_BYTES), false)
    }

    fn healthy_host() -> HostMemorySnapshot {
        HostMemorySnapshot {
            total_phys_bytes: 32 * GIB,
            avail_phys_bytes: 8 * GIB,
            total_commit_bytes: 40 * GIB,
            avail_commit_bytes: 12 * GIB,
            low_memory_notification: false,
            psi_some_avg10: Some(0.0),
            psi_full_avg10: Some(0.0),
            psi_some_delta_pct: Some(0.0),
            psi_full_delta_pct: Some(0.0),
        }
    }

    #[test]
    fn default_min_free_memory_is_fixed_512_mib_baseline() {
        assert_eq!(default_min_free_memory_bytes(0), None);
        assert_eq!(default_min_free_memory_bytes(4 * GIB), Some(512 * MIB));
        assert_eq!(default_min_free_memory_bytes(16 * GIB), Some(512 * MIB));
        assert_eq!(default_min_free_memory_bytes(64 * GIB), Some(512 * MIB));
        assert_eq!(default_min_free_memory_bytes(256 * GIB), Some(512 * MIB));
    }

    #[test]
    fn golden_vector_1_healthy_high_cache_90_pct_used_no_false_positive() {
        let host = HostMemorySnapshot {
            total_phys_bytes: 32 * GIB,
            avail_phys_bytes: 3 * GIB,
            total_commit_bytes: 40 * GIB,
            avail_commit_bytes: 6 * GIB,
            low_memory_notification: false,
            psi_some_avg10: Some(0.2),
            psi_full_avg10: Some(0.0),
            psi_some_delta_pct: Some(0.5),
            psi_full_delta_pct: Some(0.0),
        };
        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Normal
        );
        assert!(has_parallel_memory_headroom(
            &host,
            default_min_free_memory_bytes(host.total_phys_bytes)
        ));
    }

    #[test]
    fn golden_vector_2_linux_psi_short_window_burst() {
        let mut host = healthy_host();
        host.psi_some_avg10 = Some(0.5);
        host.psi_some_delta_pct = Some(12.0);
        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Soft
        );
        assert!(!has_parallel_memory_headroom(&host, Some(512 * MIB)));

        host.psi_some_delta_pct = Some(28.0);
        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Warn
        );

        host.psi_full_delta_pct = Some(18.0);
        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Critical
        );
    }

    #[test]
    fn golden_vector_3_windows_low_memory_notification_and_critical_upgrade() {
        let mut host = healthy_host();
        host.psi_some_avg10 = None;
        host.psi_full_avg10 = None;
        host.psi_some_delta_pct = None;
        host.psi_full_delta_pct = None;
        host.low_memory_notification = true;
        host.avail_phys_bytes = 2 * GIB;

        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Warn
        );
        assert!(!has_parallel_memory_headroom(&host, Some(512 * MIB)));

        host.avail_phys_bytes = 256 * MIB;
        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Critical
        );
    }

    #[test]
    fn golden_vector_4_windows_dynamic_pagefile_96_pct_commit_allowed() {
        let host = HostMemorySnapshot {
            total_phys_bytes: 32 * GIB,
            avail_phys_bytes: 4 * GIB,
            total_commit_bytes: 32 * GIB,
            avail_commit_bytes: 1310 * MIB,
            low_memory_notification: false,
            psi_some_avg10: None,
            psi_full_avg10: None,
            psi_some_delta_pct: None,
            psi_full_delta_pct: None,
        };
        assert_eq!(
            evaluate_host_memory_pressure(&host, &default_cfg()),
            MemoryPressureLevel::Normal
        );
        assert!(has_parallel_memory_headroom(&host, Some(512 * MIB)));
    }

    #[test]
    fn golden_vector_5_avail_phys_256_mib_burst_triggers_in_1s() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut burst = healthy_host();
        burst.avail_phys_bytes = 256 * MIB;

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(10, 512 * MIB, 1000, &burst, &[], t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                10,
                512 * MIB,
                1000,
                &burst,
                &[],
                t0 + Duration::from_millis(500),
                false
            ),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                10,
                512 * MIB,
                1000,
                &burst,
                &[],
                t0 + Duration::from_secs(1),
                false
            ),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 512 * MIB,
                avail_phys_bytes: 256 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Critical,
            }
        );
    }

    #[test]
    fn golden_vector_6_avail_commit_256_mib_hard_oom_triggers_critical() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut commit_oom = healthy_host();
        commit_oom.avail_phys_bytes = 4 * GIB;
        commit_oom.avail_commit_bytes = 256 * MIB;

        assert_eq!(
            evaluate_host_memory_pressure(&commit_oom, &default_cfg()),
            MemoryPressureLevel::Critical
        );

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(10, 512 * MIB, 1000, &commit_oom, &[], t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                10,
                512 * MIB,
                1000,
                &commit_oom,
                &[],
                t0 + Duration::from_secs(1),
                false
            ),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 512 * MIB,
                avail_phys_bytes: 4 * GIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Critical,
            }
        );
    }

    #[test]
    fn golden_vector_7_l2_auto_freeze_then_auto_thaw_on_recovery() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut warn_host = healthy_host();
        warn_host.avail_phys_bytes = 400 * MIB;
        let ok_host = healthy_host();

        let peers = [
            TaskMemoryPeer {
                pid: 101,
                memory_bytes: GIB,
                start_time_secs: 100,
            },
            TaskMemoryPeer {
                pid: 102,
                memory_bytes: 2 * GIB,
                start_time_secs: 200,
            },
        ];

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(102, 2 * GIB, 200, &warn_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &warn_host,
                &peers,
                t0 + Duration::from_secs(2),
                false
            ),
            MemoryGuardDecision::AutoFreezeHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 400 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Warn,
            }
        );

        let mut soft_host = healthy_host();
        soft_host.avail_phys_bytes = 800 * MIB;
        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &soft_host,
                &peers,
                t0 + Duration::from_secs(5),
                true
            ),
            MemoryGuardDecision::Allow
        );

        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &ok_host,
                &peers,
                t0 + Duration::from_secs(6),
                true
            ),
            MemoryGuardDecision::AutoThawHostPressure
        );
    }

    #[test]
    fn soft_pressure_after_auto_freeze_thaws_immediately_when_peer_exits() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut warn_host = healthy_host();
        warn_host.avail_phys_bytes = 400 * MIB;
        let mut soft_host = healthy_host();
        soft_host.avail_phys_bytes = 800 * MIB;

        let peers = [
            TaskMemoryPeer {
                pid: 101,
                memory_bytes: GIB,
                start_time_secs: 100,
            },
            TaskMemoryPeer {
                pid: 102,
                memory_bytes: 2 * GIB,
                start_time_secs: 200,
            },
        ];

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(102, 2 * GIB, 200, &warn_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &warn_host,
                &peers,
                t0 + Duration::from_secs(2),
                false
            ),
            MemoryGuardDecision::AutoFreezeHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 400 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Warn,
            }
        );

        let solo_peers = [TaskMemoryPeer {
            pid: 102,
            memory_bytes: 2 * GIB,
            start_time_secs: 200,
        }];
        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &soft_host,
                &solo_peers,
                t0 + Duration::from_secs(3),
                true
            ),
            MemoryGuardDecision::AutoThawHostPressure
        );
    }

    #[test]
    fn soft_pressure_after_auto_freeze_thaws_after_8s_grace_with_peer_active() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut warn_host = healthy_host();
        warn_host.avail_phys_bytes = 400 * MIB;
        let mut soft_host = healthy_host();
        soft_host.avail_phys_bytes = 800 * MIB;

        let peers = [
            TaskMemoryPeer {
                pid: 101,
                memory_bytes: GIB,
                start_time_secs: 100,
            },
            TaskMemoryPeer {
                pid: 102,
                memory_bytes: 2 * GIB,
                start_time_secs: 200,
            },
        ];

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(102, 2 * GIB, 200, &warn_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &warn_host,
                &peers,
                t0 + Duration::from_secs(2),
                false
            ),
            MemoryGuardDecision::AutoFreezeHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 400 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Warn,
            }
        );

        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &soft_host,
                &peers,
                t0 + Duration::from_millis(9_500),
                true
            ),
            MemoryGuardDecision::Allow
        );

        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &soft_host,
                &peers,
                t0 + Duration::from_secs(10),
                true
            ),
            MemoryGuardDecision::AutoThawHostPressure
        );
    }

    #[test]
    fn golden_vector_8_l2_auto_freeze_8s_still_pressured_escalates_to_terminate() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut warn_host = healthy_host();
        warn_host.avail_phys_bytes = 400 * MIB;

        let peers = [
            TaskMemoryPeer {
                pid: 101,
                memory_bytes: GIB,
                start_time_secs: 100,
            },
            TaskMemoryPeer {
                pid: 102,
                memory_bytes: 2 * GIB,
                start_time_secs: 200,
            },
        ];

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(102, 2 * GIB, 200, &warn_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &warn_host,
                &peers,
                t0 + Duration::from_secs(2),
                false
            ),
            MemoryGuardDecision::AutoFreezeHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 400 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Warn,
            }
        );

        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &warn_host,
                &peers,
                t0 + Duration::from_millis(9_500),
                true
            ),
            MemoryGuardDecision::Allow
        );

        assert_eq!(
            eval.evaluate(
                102,
                2 * GIB,
                200,
                &warn_host,
                &peers,
                t0 + Duration::from_secs(10),
                true
            ),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 400 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Warn,
            }
        );
    }

    #[test]
    fn golden_vector_9_single_task_l2_skips_freeze_and_terminates_directly() {
        let mut eval = MemoryGuardEvaluator::new(default_cfg());
        let mut warn_host = healthy_host();
        warn_host.avail_phys_bytes = 400 * MIB;

        let t0 = Instant::now();
        assert_eq!(
            eval.evaluate(101, 2 * GIB, 100, &warn_host, &[], t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(
                101,
                2 * GIB,
                100,
                &warn_host,
                &[],
                t0 + Duration::from_secs(2),
                false
            ),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 400 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Warn,
            }
        );
    }

    #[test]
    fn parallel_admission_honors_fixed_floors_custom_override_and_disable() {
        let mut host = healthy_host();
        host.avail_phys_bytes = 2 * GIB;
        host.avail_commit_bytes = GIB;
        assert!(has_parallel_memory_headroom(&host, Some(512 * MIB)));

        host.avail_phys_bytes = 2 * GIB - 1;
        assert!(!has_parallel_memory_headroom(&host, Some(512 * MIB)));

        host.avail_phys_bytes = 4 * GIB;
        host.avail_commit_bytes = GIB - 1;
        assert!(!has_parallel_memory_headroom(&host, Some(512 * MIB)));

        host.avail_commit_bytes = 4 * GIB;
        host.avail_phys_bytes = 2500 * MIB;
        assert!(!has_parallel_memory_headroom(&host, Some(3 * GIB)));
        host.avail_phys_bytes = 3 * GIB + 1;
        assert!(has_parallel_memory_headroom(&host, Some(3 * GIB)));

        host.avail_phys_bytes = 128 * MIB;
        assert!(has_parallel_memory_headroom(&host, None));
        assert!(has_parallel_memory_headroom(&host, Some(0)));
    }

    #[test]
    fn per_task_cap_terminates_immediately_including_observers() {
        let cfg = MemoryGuardConfig::new(Some(100 * MIB), Some(2 * GIB), true);
        let mut eval = MemoryGuardEvaluator::new(cfg);
        let host = healthy_host();
        let now = Instant::now();

        assert_eq!(
            eval.evaluate(10, 99 * MIB, 1000, &host, &[], now, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval.evaluate(10, 101 * MIB, 1000, &host, &[], now, false),
            MemoryGuardDecision::TerminatePerTaskCap {
                task_memory_bytes: 101 * MIB,
                cap_bytes: 100 * MIB,
            }
        );
    }

    #[test]
    fn tiny_task_immunity_and_observer_exemption() {
        let mut crit_host = healthy_host();
        crit_host.avail_phys_bytes = 128 * MIB;
        let t0 = Instant::now();

        let mut tiny_eval = MemoryGuardEvaluator::new(default_cfg());
        for s in 0..10 {
            assert_eq!(
                tiny_eval.evaluate(
                    10,
                    16 * MIB,
                    1000,
                    &crit_host,
                    &[],
                    t0 + Duration::from_secs(s),
                    false
                ),
                MemoryGuardDecision::Allow
            );
        }

        let mut obs_eval = MemoryGuardEvaluator::new(MemoryGuardConfig::new(
            None,
            Some(WARN_AVAIL_PHYS_FLOOR_BYTES),
            true,
        ));
        for s in 0..10 {
            assert_eq!(
                obs_eval.evaluate(
                    10,
                    2 * GIB,
                    1000,
                    &crit_host,
                    &[],
                    t0 + Duration::from_secs(s),
                    false
                ),
                MemoryGuardDecision::Allow
            );
        }
    }

    #[test]
    fn multi_task_critical_staggered_victim_ranking() {
        let mut crit_host = healthy_host();
        crit_host.avail_phys_bytes = 200 * MIB;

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

        let mut eval_101 = MemoryGuardEvaluator::new(default_cfg());
        let mut eval_102 = MemoryGuardEvaluator::new(default_cfg());
        let mut eval_103 = MemoryGuardEvaluator::new(default_cfg());
        let t0 = Instant::now();

        assert_eq!(
            eval_101.evaluate(101, 2 * GIB, 100, &crit_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval_102.evaluate(102, 2 * GIB, 200, &crit_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval_103.evaluate(103, 512 * MIB, 300, &crit_host, &peers, t0, false),
            MemoryGuardDecision::Allow
        );

        let t1 = t0 + Duration::from_secs(1);
        assert_eq!(
            eval_102.evaluate(102, 2 * GIB, 200, &crit_host, &peers, t1, false),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 200 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 1,
                pressure: MemoryPressureLevel::Critical,
            }
        );
        assert_eq!(
            eval_101.evaluate(101, 2 * GIB, 100, &crit_host, &peers, t1, false),
            MemoryGuardDecision::Allow
        );
        assert_eq!(
            eval_103.evaluate(103, 512 * MIB, 300, &crit_host, &peers, t1, false),
            MemoryGuardDecision::Allow
        );

        let t5 = t0 + Duration::from_secs(5);
        assert_eq!(
            eval_101.evaluate(101, 2 * GIB, 100, &crit_host, &peers, t5, false),
            MemoryGuardDecision::TerminateHostPressure {
                task_memory_bytes: 2 * GIB,
                avail_phys_bytes: 200 * MIB,
                min_free_bytes: 512 * MIB,
                victim_rank: 2,
                pressure: MemoryPressureLevel::Critical,
            }
        );
        assert_eq!(
            eval_103.evaluate(103, 512 * MIB, 300, &crit_host, &peers, t5, false),
            MemoryGuardDecision::Allow
        );
    }
}
