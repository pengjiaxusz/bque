# Host Memory Pressure Metrics & Process-Tree Memory Limits (Windows & Linux)

**Ticket:** `pengjiaxusz/bque#34`  
**Date:** 2026-12-06  
**Scope:** Primary OS documentation audit (Win32 / Microsoft Learn, Linux kernel `procfs` / PSI / `cgroup v2` / `man-pages`) and `bque` codebase integration audit (`/src/probe/`, `/src/job/`, `/src/governor/`, `/src/runner/`, `/src/state/`).

---

## Executive Summary

1. **Windows host pressure:** Use `GlobalMemoryStatusEx` (`ullAvailPhys` for physical RAM headroom and `ullAvailPageFile / ullTotalPageFile` for commit headroom), supplemented by `GetPerformanceInfo` (`CommitTotal`, `CommitLimit`) when `bque` itself may be nested inside a restricted Job Object. `QueryMemoryResourceNotification(LowMemoryResourceNotification)` is a cheap non-blocking secondary signal for severe physical scarcity, but its coarse OS-managed deadband makes it insufficient alone.
2. **Windows process-tree limits & accounting:** `JOB_OBJECT_LIMIT_JOB_MEMORY` enforces an unprivileged, kernel-level **hard commit-charge cap** across the entire job tree, failing over-limit allocations rather than killing the job automatically. Because `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` exposes only historical `PeakJobMemoryUsed` (not current usage), live per-job memory telemetry requires enumerating PIDs via `QueryInformationJobObject(JobObjectBasicProcessIdList)` and summing `GetProcessMemoryInfo` (`PROCESS_MEMORY_COUNTERS_EX::PrivateUsage` and `WorkingSetSize`).
3. **Linux host pressure:** Combine `/proc/meminfo` (`MemAvailable` + `SwapFree`) with PSI (`/proc/pressure/memory` `some` and `full` stall totals/averages). PSI `full` is the definitive swap/reclaim thrashing signal; graceful fallback to `/proc/meminfo` handles kernels without `CONFIG_PSI`.
4. **Linux process-tree limits & accounting:** Reject `RLIMIT_AS` (per-process, virtual address space rather than RSS, breaks modern runtimes and linkers) and `RLIMIT_RSS` (no-op since Linux 2.4.30). Prefer **opportunistic unprivileged `cgroup v2`** (via delegated user subtree or `systemd-run --user --scope` with `memory.high`, `memory.max`, `memory.oom.group=1`, and `memory.current`/`memory.peak`) with automatic fallback to single-pass `/proc/<pid>/stat` + `/proc/<pid>/statm` PGID aggregation plus `bque`'s watchdog terminator.
5. **Existing `bque` integration points:** `bque` already has almost every primitive needed—`src/probe/mod.rs` (note: contains a Windows swap/commit subtraction bug at lines 268–272), `src/job/job_object.rs`, `src/runner/execute.rs` (2s monitor loop + `WATCHDOG_EXIT_CODE`), `src/governor/worker.rs` (5s loop), `src/commands.rs` (admission headroom gate), and `src/state/storage.rs` (`TaskState` JSON schema).

---

## 1. Windows: Host Memory Pressure & Job Object Limits

All Win32 APIs evaluated below work **without administrator privileges** for a standard desktop user managing their own child processes.

### 1.1 Host Memory Pressure: `GlobalMemoryStatusEx` vs `GetPerformanceInfo`

Per Microsoft Learn ([`MEMORYSTATUSEX`](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex), [`GlobalMemoryStatusEx`](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex)):

| Field / API | Semantics (Primary Docs) | Behavior Under Runaway Allocations & Swap Thrashing |
|---|---|---|
| `ullTotalPhys` | Total actual physical RAM in bytes across all NUMA nodes. | Static denominator for physical RAM ratios. |
| `ullAvailPhys` | Physical RAM immediately reusable without writing to disk (`standby + free + zero` lists). | Drops rapidly as working sets grow; stays low during heavy paging/swap thrashing even when commit headroom still exists. |
| `dwMemoryLoad` | Approximate percentage (0–100) of physical memory in use. | Coarse integer indicator derived from physical memory usage; useful for display, less precise than `ullAvailPhys / ullTotalPhys`. |
| `ullTotalPageFile` | Current **commit limit** for the system **or the current process, whichever is smaller** (RAM + current pagefile size, or an enclosing Job Object's commit limit). | **Not** pagefile size alone. Also volatile: Windows can dynamically grow the paging file up to the administrator-configured maximum. |
| `ullAvailPageFile` | Maximum bytes the current process can commit (`<= system CommitLimit - CommitTotal`). | Approaches 0 when system commit charge nears exhaustion (triggering system-wide `ERROR_NOT_ENOUGH_MEMORY` / allocation failures). |
| `GetPerformanceInfo` ([`PERFORMANCE_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-performance_information)) | Returns system-wide `CommitTotal`, `CommitLimit`, `CommitPeak`, `PhysicalTotal`, `PhysicalAvailable`, and `PageSize` (all counts in pages). | Immune to `bque` itself running inside a memory-capped parent Job Object. Preferred when exact system-wide commit utilization (`CommitTotal / CommitLimit`) is needed. |

**Key takeaway for swap thrashing vs. commit exhaustion:**
- **Physical exhaustion / swap thrashing** manifests first as `ullAvailPhys` falling below a low threshold (e.g., `< 10–15%` of `ullTotalPhys` or `< 1 GiB`) while `ullAvailPageFile` may still be large because Windows is actively paging working sets out to disk.
- **Commit exhaustion** manifests as `ullAvailPageFile` (or `CommitLimit - CommitTotal`) approaching 0, at which point new private allocations fail across the entire machine.
- Therefore, Windows host memory pressure MUST track **both** `ullAvailPhys` (physical pressure) **and** commit headroom (`ullAvailPageFile / ullTotalPageFile` or `GetPerformanceInfo` `CommitTotal / CommitLimit`) separately—never by subtracting `ullAvailPhys` from `ullAvailPageFile`.

### 1.2 `CreateMemoryResourceNotification` & `QueryMemoryResourceNotification`

Per Microsoft Learn ([`CreateMemoryResourceNotification`](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-creatememoryresourcenotification), [`QueryMemoryResourceNotification`](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-querymemoryresourcenotification)):

- `CreateMemoryResourceNotification(LowMemoryResourceNotification)` returns a system-wide kernel event handle signaled when **available physical memory** is running low; `QueryMemoryResourceNotification` checks it without blocking.
- Requires no elevated privileges; minimum supported OS is Windows XP / Server 2003.
- **Limitations:**
  1. **Unconfigurable OS thresholds & deadband:** Microsoft explicitly documents that there is a range of memory availability where neither `LowMemoryResourceNotification` nor `HighMemoryResourceNotification` is signaled.
  2. **Physical-only, late trigger:** It reflects physical memory scarcity (designed to prompt apps to trim caches), not commit-limit exhaustion, and typically fires only once physical RAM is already severely depleted.
- **Recommendation:** Treat `LowMemoryResourceNotification == TRUE` as an immediate **hard corroboration signal** (block new task admission / trigger pressure response) alongside quantitative `GlobalMemoryStatusEx` thresholds, rather than as the sole pressure metric.

### 1.3 Job Object Memory Limits & Accounting

Windows Job Objects require no admin privileges when created by a user for their own child processes, and support nested jobs since Windows 8 / Server 2012.

#### Hard Limit: `JOB_OBJECT_LIMIT_JOB_MEMORY`
Per [`JOBOBJECT_BASIC_LIMIT_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information) and [`JOBOBJECT_EXTENDED_LIMIT_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information):

- Configured via `SetInformationJobObject(handle, JobObjectExtendedLimitInformation, ...)` with `LimitFlags |= JOB_OBJECT_LIMIT_JOB_MEMORY` and `JobMemoryLimit` in bytes.
- **What it limits:** The job-wide sum of **committed virtual memory** (private commit charge) across all processes in the job (including nested child jobs). It does **not** directly cap resident working set; Microsoft confirms no public Win32 API enforces a hard aggregate resident-memory cap across a Job Object (`JOB_OBJECT_LIMIT_WORKINGSET` is per-process and induces paging rather than bounding aggregate physical RAM).
- **What happens on breach:** When a process attempts to commit memory that would exceed `JobMemoryLimit`, **the commit call fails** (e.g., `VirtualAlloc` returns `NULL` / `ERROR_NOT_ENOUGH_MEMORY`), and if an I/O completion port is associated, `JOB_OBJECT_MSG_JOB_MEMORY_LIMIT` is posted. **Windows does NOT automatically terminate the job.** Most compilers/linkers (`cl.exe`, `link.exe`, `rustc`, `lld`) abort on allocation failure, but some runtimes or retry loops can stall or thrash after failed allocations.
- **Completion port delivery caveat:** Per [`JOBOBJECT_ASSOCIATE_COMPLETION_PORT`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port), `JOB_OBJECT_MSG_JOB_MEMORY_LIMIT` is **not guaranteed** to be delivered ("messages are intended only as notifications and their delivery to the completion port is not guaranteed"). By contrast, soft notification limits set via `JobObjectNotificationLimitInformation` ([`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_notification_limit_information), Windows 8+) produce `JOB_OBJECT_MSG_NOTIFICATION_LIMIT` messages whose delivery **is guaranteed**, and can be inspected via `QueryInformationJobObject(JobObjectLimitViolationInformation)` ([`JOBOBJECT_LIMIT_VIOLATION_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_limit_violation_information)).
- **Preserve existing flags:** Calling `SetInformationJobObject(JobObjectExtendedLimitInformation)` **replaces** `LimitFlags`. Any call that sets `JOB_OBJECT_LIMIT_JOB_MEMORY` MUST retain `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (already set in `src/job/job_object.rs:59`).

#### Accounting: Peak vs. Current Process-Tree Memory
- **`QueryInformationJobObject(JobObjectExtendedLimitInformation)`:** Returns `PeakJobMemoryUsed` (peak commit of all processes currently associated with the job) and `PeakProcessMemoryUsed` (peak commit of any process ever associated with the job). Tracked continuously by the kernel even without limits set, so **short-lived compiler spikes are captured in `PeakJobMemoryUsed`**.
- **`QueryInformationJobObject(JobObjectBasicAccountingInformation)`:** Per [`JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_accounting_information), tracks CPU times, process counts, and page fault count—**no memory usage fields**.
- **Current live usage gap:** Neither `JobObjectExtendedLimitInformation` nor `JobObjectBasicAccountingInformation` exposes *current* aggregate memory usage (`JOBOBJECT_LIMIT_VIOLATION_INFORMATION::JobMemory` is only populated upon a notification-limit violation).
- **Recommended live aggregation:**
  1. Call `QueryInformationJobObject(handle, JobObjectBasicProcessIdList, ...)` ([`JOBOBJECT_BASIC_PROCESS_ID_LIST`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list)) to get all active PIDs in the job (including nested child jobs; resize buffer if `NumberOfProcessIdsInList < NumberOfAssignedProcesses`). This is far cheaper and cleaner than `CreateToolhelp32Snapshot` (which snapshots every process on the host).
  2. For each PID, call `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid)` and `GetProcessMemoryInfo` ([`GetProcessMemoryInfo`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo)) with [`PROCESS_MEMORY_COUNTERS_EX`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex):
     - Sum `PrivateUsage` for live tree commit charge (matches what `JOB_OBJECT_LIMIT_JOB_MEMORY` enforces).
     - Sum `WorkingSetSize` for live tree resident footprint (or `PrivateWorkingSetSize` via [`PROCESS_MEMORY_COUNTERS_EX2`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2) on Windows 10/11 22H2+ with Sept 2023 CU if excluding shared DLLs is desired).
  3. Because `bque` already enables `Win32_System_ProcessStatus`, `Win32_System_JobObjects`, `Win32_System_SystemInformation`, and `Win32_System_Threading` in `Cargo.toml:22-34`, `GetPerformanceInfo`, `GetProcessMemoryInfo`, `PROCESS_MEMORY_COUNTERS_EX`, and `JOBOBJECT_BASIC_PROCESS_ID_LIST` require **zero new crate dependencies** and minimal feature additions (`Win32_System_Memory` only if `CreateMemoryResourceNotification` is added; `Win32_System_IO` only if an IOCP listener is added).

---

## 2. Linux: Host Memory Pressure & Process-Tree Limits

### 2.1 Host Memory Pressure: `/proc/meminfo` & PSI (`/proc/pressure/memory`)

#### `/proc/meminfo`
Per Linux kernel documentation ([`proc.html`](https://docs.kernel.org/filesystems/proc.html), [`overcommit-accounting.html`](https://docs.kernel.org/mm/overcommit-accounting.html)):

- **`MemAvailable`:** Kernel estimate of how much memory is available for starting new applications **without swapping**, computed from `MemFree`, `SReclaimable`, file LRU lists, and per-zone low watermarks. Always prefer `MemAvailable` over `MemFree` (which ignores reclaimable page cache) and over `MemFree + Buffers + Cached` (which overestimates available RAM by ignoring active/unreclaimable cache and watermarks).
- **`SwapTotal` / `SwapFree`:** Essential to detect active swap consumption and impending OOM when `MemAvailable` is already low. Rapidly falling `SwapFree` (or `SwapFree / SwapTotal < 15%` alongside low `MemAvailable`) indicates active swap pressure.
- **`CommitLimit` / `Committed_AS`:** `CommitLimit = (RAM - HugeTLB) * vm.overcommit_ratio/100 + Swap`. Only enforced when `vm.overcommit_memory = 2` (strict no-overcommit). Under Linux's default heuristic mode (`vm.overcommit_memory = 0`), `Committed_AS` routinely exceeds `CommitLimit` without actual physical pressure (e.g., sparse virtual allocations), so it should only gate admission if `/proc/sys/vm/overcommit_memory` is `2`.

#### PSI (`/proc/pressure/memory`)
Per Linux kernel documentation ([`psi.html`](https://docs.kernel.org/accounting/psi.html)):

```text
some avg10=0.00 avg60=0.00 avg300=0.00 total=0
full avg10=0.00 avg60=0.00 avg300=0.00 total=0
```

- **`some`:** Percentage of time (10s / 60s / 300s moving averages, plus cumulative `total` in microseconds) in which **at least one** task is stalled on memory (direct reclaim, swap-in, thrashing page cache refaults).
- **`full`:** Percentage of time in which **all non-idle tasks** are stalled on memory simultaneously. The kernel docs explicitly define extended `full` stall time as **thrashing** where CPU cycles are wasted.
- **Unprivileged access & polling vs. triggers:**
  - Reading `/proc/pressure/memory` is unprivileged and cheap (a single ~100-byte virtual file read). Computing `delta(total_us) / elapsed_us` over `bque`'s existing 2s/5s loop gives immediate stall ratio without the lag of `avg10`.
  - Event-driven `poll()`/`epoll()` triggers (`<some|full> <stall_us> <window_us>`) are also supported for **unprivileged** users, with the kernel restriction that the window size must be a **multiple of 2 seconds** (within 500ms–10s, so 2s, 4s, 6s, 8s, or 10s).
  - **Availability fallback:** Requires kernel `CONFIG_PSI=y` (and `psi=1` if `CONFIG_PSI_DEFAULT_DISABLED=y`). If `/proc/pressure/memory` returns `ENOENT` or `EOPNOTSUPP`, gracefully fall back to `/proc/meminfo` (`MemAvailable` + `SwapFree`).

### 2.2 Process-Group RSS/PSS Aggregation (`/proc/<pid>/stat`, `statm`, `smaps_rollup`)

`bque` already places each Unix child in its own process group via `libc::setpgid(0, 0)` (`src/runner/execute.rs:186-191`) and walks `/proc/<pid>/stat` matching `pgid` (`src/job/job_object.rs:270-307`).

| Interface | Metrics | Accuracy | Overhead & Contention | Recommendation |
|---|---|---|---|---|
| `/proc/<pid>/stat` (field 24: `rss`) | Resident pages (`rss * PAGE_SIZE`) | Approximate (kernel split-counter per-thread RSS cache) | **Zero extra `open()` calls**—already read by `sum_linux_pgid_cpu_time_ms` | Best default for 2s loop if only RSS is needed. |
| `/proc/<pid>/statm` ([`proc_pid_statm(5)`](https://man7.org/linux/man-pages/man5/proc_pid_statm.5.html)) | `size`, `resident`, `shared`, `text`, `data` (in pages) | Approximate (same kernel split-counter optimization); double-counts shared pages across sibling processes | Very low (O(1) kernel counter read, no page-table walk) | Cheap if `shared` vs `resident` breakdown is wanted alongside `/proc/<pid>/stat`. |
| `/proc/<pid>/status` ([`proc_pid_status(5)`](https://man7.org/linux/man-pages/man5/proc_pid_status.5.html)) | `VmRSS`, `RssAnon`, `RssFile`, `RssShmem`, **`VmSwap`**, `VmHWM` | Approximate (same split-counter note), but adds **`VmSwap`** (swapped-out anonymous private memory) | Low (O(1) read, slightly larger text parse than `statm`) | Useful when tracking `VmRSS + VmSwap` for swap-thrashing builds. |
| `/proc/<pid>/smaps_rollup` ([`proc.html`](https://docs.kernel.org/filesystems/proc.html)) | Accurate `Rss`, **`Pss`**, `Swap`, `SwapPss` | **Exact**; `Pss` eliminates double-counting of shared libraries and `mmap`'d files | **High:** takes `mmap_lock` (read) and walks all VMAs + page tables (`proc_pid_statm(5)` explicitly warns it is "much slower") | **Do NOT poll every 2s** across large compiler/linker trees (`rustc`/`lld` with thousands of VMAs). Reserve for on-demand diagnostics (`bque status`) or only when RSS approaches a soft limit to avoid false positives from shared mappings. |

**Edge cases of PGID `/proc` polling:**
1. **Short-lived compiler children:** Unlike CPU ticks (`cutime`/`cstime` in `/proc/<pid>/stat`, used in `src/job/job_object.rs:291-297`), Linux has no cumulative child-memory field in `/proc/<pid>/stat`. A short-lived `cc1`/`rustc` process that spikes and exits between 2-second polls is invisible to `/proc` polling (whereas cgroup v2 `memory.peak` captures it in-kernel).
2. **PGID escape:** A descendant that calls `setsid()` or `setpgid()` leaves the tracked PGID and is missed by PGID scanning (again, cgroup v2 tracks all descendants regardless of PGID/SID).

### 2.3 Enforcement: Unprivileged `cgroup v2` vs. `RLIMIT_AS` in a Daemonless CLI

#### Why `RLIMIT_AS` and `RLIMIT_RSS` Are Unsuitable
Per [`getrlimit(2)`](https://man7.org/linux/man-pages/man2/getrlimit.2.html):
- **`RLIMIT_RSS`:** Explicitly documented as having effect **only in Linux 2.4.x (`x < 30`)**; it is a no-op on modern kernels.
- **`RLIMIT_AS`:** Caps **virtual address space** (`brk`, `mmap`, `mremap` fail with `ENOMEM`; stack growth triggers `SIGSEGV`) **per process**, not per process tree:
  1. Modern build tools and runtimes (JVM, Go, V8/Node.js, `rustc`/jemalloc, `lld` `mmap`-ing large object files, sanitizers) reserve gigabytes of virtual address space without committing or faulting it into RAM, causing spurious `ENOMEM` crashes under `RLIMIT_AS`.
  2. Because it is per-process, `make -j16` or `cargo build` spawning 16 compiler processes can still consume `16 × RLIMIT_AS` across the tree.
- **Verdict:** Do **not** use `RLIMIT_AS` or `RLIMIT_RSS` for `bque` tree memory limits.

#### Unprivileged `cgroup v2`
Per Linux kernel [`cgroup-v2.html`](https://docs.kernel.org/admin-guide/cgroup-v2.html) and [`systemd-run(1)`](https://www.freedesktop.org/software/systemd/man/258/systemd-run.html):

- **Capabilities:**
  - `memory.high`: Throttles allocations and forces direct reclaim without invoking OOM killer—ideal for soft throttling under host pressure.
  - `memory.max`: Hard tree-wide limit; invokes the **cgroup-scoped OOM killer** if reclaim cannot satisfy the limit (never kills processes outside the cgroup).
  - `memory.oom.group = 1`: Treats the build tree as an indivisible unit so the OOM killer terminates the entire tree cleanly rather than leaving wedged parent/child build processes.
  - `memory.current` & `memory.peak`: O(1) kernel-maintained tree-wide usage and peak (catches short-lived compiler spikes and PGID-escaping descendants).
  - `memory.pressure`: Per-job PSI file (`some`/`full`).
  - `cgroup.kill` (write `1`): Atomic kernel-level kill of the entire cgroup tree, immune to fork races.
- **Unprivileged delegation in a daemonless CLI:**
  - Direct `mkdir` under `/sys/fs/cgroup` fails with `EACCES` unless the user owns a delegated subtree (write access to directory + `cgroup.procs` + `cgroup.subtree_control`, with `memory` present in `cgroup.controllers`).
  - On modern systemd-based Linux desktops/servers (Ubuntu 22.04+, Fedora, Arch), `systemd --user` holds a delegated cgroup v2 subtree for the user session. A daemonless CLI can launch a child in an isolated transient scope without breaking TTY inheritance (`Stdio::inherit()`, per ADR-0004) via:
    ```bash
    systemd-run --user --scope --quiet \
      -p MemoryHigh=<bytes> -p MemoryMax=<bytes> -p MemorySwapMax=<bytes> \
      -- <command...>
    ```
    (Note: `--scope` executes the command synchronously in the caller's process/TTY context rather than detaching to a background service.)
  - Alternatively, if `bque` is already running inside a user-writable delegated cgroup directory with `memory` in `cgroup.controllers`, it can create a child cgroup directly via filesystem syscalls without invoking `systemd-run`.
- **Where cgroup v2 is unavailable:** Minimal containers (Docker/CI without cgroup delegation), non-systemd distros, or WSL2 with `systemd=false`. Therefore, `bque` must implement a **two-tier Linux strategy**:
  - **Tier 1 (opportunistic):** Delegated `cgroup v2` (direct or `systemd-run --user --scope`) for kernel-enforced `memory.high`/`memory.max` and O(1) `memory.current`/`memory.peak`.
  - **Tier 2 (universal fallback):** PGID `/proc/<pid>/stat` (+ `statm`/`status`) polling inside `run_activity_monitor` with software watchdog termination via `JobObject::terminate` (`SIGTERM` -> 200ms -> `SIGKILL` on `-pgid`) when tree RSS exceeds the configured limit.

### 2.4 WSL2 Quirks

Per Microsoft Learn ([`wsl-config`](https://learn.microsoft.com/en-us/windows/wsl/wsl-config)):

1. **VM-scoped RAM & Swap:** WSL2 runs in a Hyper-V utility VM defaulting to `memory = 50%` of Windows host RAM and `swap = 25%` of Windows host RAM (backed by `%Temp%\swap.vhdx`). `/proc/meminfo` reflects the **VM allocation**, not the Windows host's total RAM—and swap thrashing in WSL2 hits a virtual VHDX on the host filesystem, degrading both Linux and Windows I/O.
2. **`autoMemoryReclaim` (default `dropCache`):** WSL2 aggressively drops Linux page cache to return memory to Windows, making `MemFree`/`Cached` swing sharply. Rely on `MemAvailable`, not `MemFree`.
3. **`systemd` defaults to `false`:** In `/etc/wsl.conf`, `[boot] systemd=false` by default (unless enabled by the user or distro). Even though WSL2 mounts cgroup v2 by default (`[automount] cgroups=v2`, `[wsl2] isolateDistroCgroup=true`), without `systemd=true` there is no user D-Bus/delegated cgroup subtree, so unprivileged `systemd-run --user --scope` is unavailable and `bque` must fall back cleanly to Tier 2 (PGID `/proc` monitoring).
4. **PSI kernel support:** Modern WSL2 6.6+ kernels ship with `CONFIG_PSI=y` (`/proc/pressure/memory` readable), whereas older 5.10/5.15 WSL2 kernels often lacked `CONFIG_PSI` (`ENOENT`). Probing `/proc/pressure/memory` at startup and falling back to `/proc/meminfo` handles both seamlessly.

---

## 3. Current `bque` Codebase Integration Points

Auditing `/tmp/wt-bque-34` reveals clean, pre-existing extension hooks across five modules, plus one Windows memory-reporting bug to fix first.

### 3.1 `src/probe/mod.rs` — Host Telemetry & Windows Commit/Swap Bug
- **Existing hooks:**
  - `MemorySnapshot` (`src/probe/mod.rs:45-51`) and `query_memory()` (`src/probe/mod.rs:243-290`) already query `/proc/meminfo` on Linux and `GlobalMemoryStatusEx` on Windows.
  - `probe_host()` (`src/probe/mod.rs:98-124`) calls `query_memory()` alongside `query_disk_free_gb()` (`statvfs` / `GetDiskFreeSpaceExW` + `fs::canonicalize`).
- **Bug to fix (`src/probe/mod.rs:268-272`):**
  ```rust
  let swap_total_bytes = status.ullTotalPageFile.saturating_sub(status.ullTotalPhys);
  let swap_avail_bytes = status
      .ullAvailPageFile
      .saturating_sub(status.ullAvailPhys)
      .min(swap_total_bytes);
  ```
  Subtracting `ullAvailPhys` from `ullAvailPageFile` conflates physical RAM availability with virtual commit headroom, misrepresenting Windows memory pressure when RAM is full of active pages or standby cache.
- **Recommended extension:**
  - Expose a lightweight, disk-free `pub fn query_host_memory() -> Result<HostMemoryPressure>` (no `statvfs`/`canonicalize`) returning:
    - Common fields: `total_ram_mb`, `available_ram_mb`, `swap_total_mb`, `swap_available_mb`.
    - Windows fields: `commit_total_mb`, `commit_limit_mb` (via `GetPerformanceInfo` or `ullTotalPageFile - ullAvailPageFile`), `low_memory_signaled: Option<bool>` (via `QueryMemoryResourceNotification`).
    - Linux fields: `psi_some_avg10: Option<f64>`, `psi_full_avg10: Option<f64>`, `psi_some_total_us: Option<u64>`, `psi_full_total_us: Option<u64>` (parsed from `/proc/pressure/memory` when present).

### 3.2 `src/job/job_object.rs` — Process-Tree Limits & Memory Accounting
- **Existing hooks:**
  - `JobObject` (`src/job/job_object.rs:23-31`) abstracts Windows `HANDLE` and Unix `pgid: AtomicI32`.
  - `JobObject::create` (`src/job/job_object.rs:37-92`) already calls `SetInformationJobObject(JobObjectExtendedLimitInformation)` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (`src/job/job_object.rs:58-66`).
  - `JobObject::total_cpu_time_ms` (`src/job/job_object.rs:136-169`) and `sum_linux_pgid_cpu_time_ms` (`src/job/job_object.rs:270-307`) already perform per-job accounting on both platforms.
  - `JobObject::terminate` (`src/job/job_object.rs:172-206`) already kills the entire process tree (`TerminateJobObject` on Windows; `SIGTERM` -> 200ms -> `SIGKILL` on `-pgid` on Unix).
- **Recommended extensions:**
  - Add `JobObject::set_memory_limit(&self, limit_bytes: u64) -> Result<()>`:
    - Windows: `SetInformationJobObject(JobObjectExtendedLimitInformation)` with `LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_JOB_MEMORY` and `JobMemoryLimit = limit_bytes as usize` (preserving `KILL_ON_JOB_CLOSE`).
    - Linux: write `memory.max` (and `memory.oom.group = 1`) if attached to a delegated cgroup v2; otherwise return `Ok(())` and rely on software watchdog enforcement in `run_activity_monitor`.
  - Add `JobObject::memory_usage(&self) -> Option<JobMemoryUsage>` (`current_rss_bytes`, `current_commit_bytes`, `peak_bytes`):
    - Windows: `QueryInformationJobObject(JobObjectExtendedLimitInformation)` for `PeakJobMemoryUsed` + `QueryInformationJobObject(JobObjectBasicProcessIdList)` + `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `GetProcessMemoryInfo(PROCESS_MEMORY_COUNTERS_EX)` summed across job PIDs.
    - Linux: read `memory.current` / `memory.peak` if cgroup v2 is active; otherwise extend the existing `/proc/<pid>/stat` PGID scan in `src/job/job_object.rs:270-326` to parse field 24 (`rss`, index 21 after `')'`) in the **same pass** (zero extra syscalls) and optionally track a monotonic software peak in `JobObject`.

### 3.3 `src/runner/execute.rs` — 2s Monitor Loop & Watchdog Enforcement
- **Existing hooks:**
  - `execute_child_command_internal` (`src/runner/execute.rs:152-269`) preserves `Stdio::inherit()` (`lines 174-176`) and sets `setpgid(0, 0)` in `pre_exec` (`lines 185-192`). Optional cgroup v2 attachment (moving child PID or launching via `systemd-run --user --scope`) integrates here without breaking TTY inheritance.
  - `run_activity_monitor` (`src/runner/execute.rs:271-373`) runs on `SAMPLE_INTERVAL = 2s` (`line 27`), respects `is_host_frozen()` (`line 320`), updates `TaskState` via `storage.update_task_activity(...)` (`lines 347-354`), and terminates runaway tasks via `job.terminate(WATCHDOG_EXIT_CODE as u32)` (`lines 305-307, 368-370`, exit code `124`).
- **Recommended extension:**
  - Sample `job.memory_usage()` inside `run_activity_monitor` alongside `job.total_cpu_time_ms()`.
  - If a `--max-memory` software fallback limit is active (e.g., Linux without cgroup v2) and `current_rss_bytes > limit_bytes`, terminate via `job.terminate(...)` with a distinct diagnostic message (and consider whether to reuse exit code `137` for OOM-kill convention vs `WATCHDOG_EXIT_CODE = 124`).

### 3.4 `src/commands.rs` & `src/governor/worker.rs` — Admission Gate & Dynamic Pressure Governor
- **Existing hooks:**
  - **Admission headroom gate (`src/commands.rs:178-206`):** Before calling `storage.can_admit(...)`, `handle_run` checks `cpu_headroom_ok` (`sample_system_cpu_load(80ms) < AUTO_PARALLEL_MAX_HOST_CPU` at `0.70`) and bypasses it only when `!has_busy_active` (preventing deadlock for the first task).
    - **Extension:** Add `mem_headroom_ok` right beside `cpu_headroom_ok` (using `query_host_memory()`), gating concurrent admission when host available RAM is critically low or Linux PSI `full` indicates thrashing—while keeping `!has_busy_active` so a lone build is never starved.
  - **Dynamic governor (`src/governor/worker.rs:17-66`):** Polls every 5s (`lines 34-39`), computes `host_rate`, applies oversubscription sharing, and calls `job_object.set_cpu_rate(...)` (`line 52`).
    - **Extension:** Sample `query_host_memory()` on the same 5s cadence to throttle CPU rate (slowing allocation velocity of parallel `rustc`/`cl` workers) or adjust cgroup `memory.high` under host memory pressure, without spawning an extra background thread.

### 3.5 `src/state/storage.rs` — Daemonless State Schema
- **Existing hooks:**
  - `TaskState` (`src/state/storage.rs:60-87`) persists per-task telemetry in `tasks/task_<pid>.json` with `#[serde(default)]` for forward/backward compatibility, updated atomically by `update_task_activity` (`src/state/storage.rs:515-540`).
- **Recommended extension:**
  - Add optional `#[serde(default)]` memory fields to `TaskState` (`mem_rss_mb: u64`, `mem_peak_mb: u64`, `mem_limit_mb: Option<u64>`) so `bque status` and `bque status --json` expose per-task memory usage and limits while preserving daemonless state-file coordination (ADR-0002).

---

## 4. Summary Decision Matrix

| Concern | Windows (Unprivileged) | Linux (Unprivileged, Daemonless) |
|---|---|---|
| **Host physical pressure** | `GlobalMemoryStatusEx::ullAvailPhys` (+ `QueryMemoryResourceNotification(LowMemory)` corroboration) | `/proc/meminfo` `MemAvailable` |
| **Host swap / commit thrashing** | `GlobalMemoryStatusEx::ullAvailPageFile / ullTotalPageFile` (or `GetPerformanceInfo` `CommitTotal / CommitLimit`) | `/proc/pressure/memory` (`full` & `some` `total` delta / `avg10`) + `/proc/meminfo` `SwapFree` |
| **Per-tree live accounting** | `QueryInformationJobObject(JobObjectBasicProcessIdList)` + `GetProcessMemoryInfo(PROCESS_MEMORY_COUNTERS_EX)` (`PrivateUsage` + `WorkingSetSize`) | Tier 1: cgroup v2 `memory.current`; Tier 2: `/proc/<pid>/stat` field 24 (`rss`) in existing PGID scan (`statm`/`status` if `VmSwap` needed; avoid polling `smaps_rollup`) |
| **Per-tree peak accounting** | `QueryInformationJobObject(JobObjectExtendedLimitInformation)::PeakJobMemoryUsed` (catches short-lived children) | Tier 1: cgroup v2 `memory.peak` (catches short-lived children); Tier 2: software max over 2s `/proc` samples |
| **Per-tree hard limit** | `JOB_OBJECT_LIMIT_JOB_MEMORY` (commit cap; fails allocations; pair with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` + optional `JobObjectNotificationLimitInformation` IOCP) | Tier 1: delegated cgroup v2 / `systemd-run --user --scope` (`memory.high`, `memory.max`, `memory.oom.group=1`); Tier 2: software RSS watchdog in `run_activity_monitor` (`JobObject::terminate`); **never** `RLIMIT_AS` / `RLIMIT_RSS` |
| **WSL2 / container fallback** | N/A | Probe `/proc/pressure/memory` (`ENOENT` -> `/proc/meminfo` only) and cgroup v2 delegation (`systemd=false` -> Tier 2 PGID watchdog); rely on `MemAvailable` under `autoMemoryReclaim` |

---

## Primary Sources

- Microsoft Learn — [`GlobalMemoryStatusEx`](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-globalmemorystatusex) & [`MEMORYSTATUSEX`](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex)
- Microsoft Learn — [`GetPerformanceInfo`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getperformanceinfo) & [`PERFORMANCE_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-performance_information)
- Microsoft Learn — [`CreateMemoryResourceNotification`](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-creatememoryresourcenotification) & [`QueryMemoryResourceNotification`](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-querymemoryresourcenotification)
- Microsoft Learn — [`JOBOBJECT_BASIC_LIMIT_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information), [`JOBOBJECT_EXTENDED_LIMIT_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information), [`JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_accounting_information)
- Microsoft Learn — [`JOBOBJECT_ASSOCIATE_COMPLETION_PORT`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port), [`JOBOBJECT_NOTIFICATION_LIMIT_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_notification_limit_information), [`JOBOBJECT_LIMIT_VIOLATION_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_limit_violation_information), [`JOBOBJECT_BASIC_PROCESS_ID_LIST`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list)
- Microsoft Learn — [`GetProcessMemoryInfo`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo), [`PROCESS_MEMORY_COUNTERS_EX`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex), [`PROCESS_MEMORY_COUNTERS_EX2`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2)
- Microsoft Learn — [Advanced settings configuration in WSL](https://learn.microsoft.com/en-us/windows/wsl/wsl-config)
- Linux Kernel Documentation — [The `/proc` Filesystem (`proc.html`)](https://docs.kernel.org/filesystems/proc.html)
- Linux Kernel Documentation — [Overcommit Accounting (`overcommit-accounting.html`)](https://docs.kernel.org/mm/overcommit-accounting.html)
- Linux Kernel Documentation — [PSI - Pressure Stall Information (`psi.html`)](https://docs.kernel.org/accounting/psi.html)
- Linux Kernel Documentation — [Control Group v2 (`cgroup-v2.html`)](https://docs.kernel.org/admin-guide/cgroup-v2.html)
- Linux `man-pages` — [`proc_pid_statm(5)`](https://man7.org/linux/man-pages/man5/proc_pid_statm.5.html), [`proc_pid_status(5)`](https://man7.org/linux/man-pages/man5/proc_pid_status.5.html), [`getrlimit(2)`](https://man7.org/linux/man-pages/man2/getrlimit.2.html)
- systemd Documentation — [`systemd-run(1)`](https://www.freedesktop.org/software/systemd/man/258/systemd-run.html)
