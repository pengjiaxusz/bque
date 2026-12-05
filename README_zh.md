# bque

[English](README.md) | [简体中文](README_zh.md)

[![CI](https://github.com/pengjiaxusz/bque/actions/workflows/ci.yml/badge.svg)](https://github.com/pengjiaxusz/bque/actions)
[![Release](https://img.shields.io/github/v/release/pengjiaxusz/bque)](https://github.com/pengjiaxusz/bque/releases/latest)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE)

**bque**（Build Queue & Resource Governor）是一个面向 Windows 与 Linux 平台的高性能、无守护进程（Daemonless）系统级工具。用于协调多项目/多工作树间的繁重编译与后台任务排队，通过 Windows Job Object 实现动态 CPU 配额管控，并为基准测试（跑分/Profiling）提供完全纯净且不受干扰的 CPU 运行环境。

---

## 为什么需要 bque？

### 1. 多项目并行争抢问题
在同时维护多个代码仓库、Git 工作树（Worktrees）或跨语言项目（如 C++ CMake/Ninja、Rust Cargo、Go、Node.js 等）时，后台编译与测试容易相互踩踏：
- 多个编译同时触发导致 CPU 瞬间打满 100%，磁盘与内存带宽被挤爆；
- 前台工具（IDE、浏览器、终端）发生丢帧、卡顿与输入延迟；
- 共享编译缓存或构建目录并发访问引发锁争用与依赖损坏。

### 2. 跑分与基准测试被干扰问题
进行精准的性能跑分（Benchmark）或 Profiling 时，必须拥有**绝对干净的 CPU 运行环境**：
- 仅将编译设为 `Idle` 优先级**远远不够**：Windows 调度器在空闲核心或超线程空隙中仍会调度 Idle 线程；
- 共享 L3 缓存被污染击穿、内存总线竞争会导致跑分结果波动 5%–25%；
- 多核高负荷编译会触发 CPU 功耗墙（PL1/PL2）降频与温度墙，压低单核最高睿频加速。

`bque` 通过引入**干净跑分锁（Clean-Room Benchmark Lock）**解决此痛点：
- `bque bench` 独占执行跑分时，自动调用内核级进程挂起接口（`NtSuspendProcess`），秒级**冻结（Suspend）当前正在运行的所有后台编译进程树**（CPU 占用瞬间归 0.0%）；
- 自动将跑分提升至 `High` 优先级，并支持绑定大核（Performance Cores）；
- 跑分结束时，自动通过 `NtResumeProcess` 无缝唤醒挂起的编译任务，**绝不丢失前序编译成果**。

---

## 核心特性

- **无守护进程架构（Daemonless）**：完全基于 Windows 内核原生对象（`Named Mutex`、`Job Object`、`Virtual Memory`）。无需任何常驻后台服务或守护进程；若进程崩溃或被强杀，内核通过 `AbandonedMutex` 自动安全移交锁。
- **微秒级极致轻量（<2ms 启动）**：纯 Rust 编写，零重型运行时，执行命令开销几乎无法感知。
- **进程优先级自动降级**：默认以 `Idle` 优先级启动任务，编译子孙进程树（`cl.exe`、`clang`、`rustc`、`ninja` 等）全量自动继承，前台操作永远丝滑。
- **Job Object 动态 CPU 软上限（Soft-Cap）**：支持灵活设定 CPU 配额（如 35%、50%、75%、100%）。软上限语义保证：系统空闲时允许满载利用全部 CPU，只有在前台应用需要资源或发生争抢时才精准限流。
- **纯净跑分模式（`bque bench`）**：
  - 自动获取跑分独占排他锁；
  - 秒级挂起冻结后台所有运行中的编译进程树；
  - 跑分提速至 `High` 优先级并可指定核心亲和性（`p-cores` / `e-cores`）；
  - 跑分退出后瞬间原位恢复所有编译任务。
- **动态争抢调速器（Dynamic Contention Governor）**：后台独立线程每 5s 周期采样系统整体 CPU 争抢情况。当检测到外部系统负载过高时自适应调节编译配额，空闲时自动放开。
- **全局状态自省**：通过 `bque status` 实时查看当前持锁者、排队任务队列、观察者及挂起状态。

---

## 安装方式

### 一键快速安装（推荐）
**Windows（PowerShell）**——**无需管理员权限**，自动下载安装至 `$env:LOCALAPPDATA\bque\bin` 并配置 `PATH`：
```powershell
irm https://github.com/pengjiaxusz/bque/releases/latest/download/install.ps1 | iex
```

**Linux（`x86_64`）**——自动下载静态编译二进制并安装至 `${XDG_DATA_HOME:-$HOME/.local/share}/bque/bin`（可通过 `BQUE_INSTALL_DIR` 自定义）：
```sh
curl -fsSL https://github.com/pengjiaxusz/bque/releases/latest/download/install.sh | sh
```

### 预编译二进制下载
前往 [GitHub Releases](https://github.com/pengjiaxusz/bque/releases/latest) 下载：
- **Windows (`x86_64`)**：`bque-windows-x86_64.zip` 或 `bque.exe`
- **Linux (`x86_64`, 静态 musl)**：`bque-linux-x86_64.tar.gz` 或 `bque-linux-x86_64`

### 源码编译安装
```bash
git clone https://github.com/pengjiaxusz/bque.git
cd bque
cargo install --path .
```

确保 `%USERPROFILE%\.cargo\bin` 已加入系统环境变量 `PATH`。

### 更新已安装的版本
`bque` 可以自更新：从 GitHub Releases 下载最新的 `bque.exe` 到当前可执行文件旁边，把正在运行的旧文件改名为 `bque.exe.old` 后换上新文件，全程无需管理员权限，也不用重装。
```powershell
bque update            # 下载最新发布版覆盖当前二进制
bque update --check    # 只检查有没有更新，不下载
bque update --tag v0.1.2 --force   # 指定版本，已是最新也强制重装
```

如果你要的改动在本地仓库里、还没发版，就从工作区直接安装，让二进制和源码对齐：
```powershell
cd D:\path\to\bque
cargo install --path . --force
```

两条路可以混用，但写入的不是同一个文件：`bque update` 覆盖的是**它自己**（你调用的那个 `bque.exe`），`cargo install` 固定写 `%USERPROFILE%\.cargo\bin\bque.exe`。用 `Get-Command bque` 看当前解析到哪一个，用 `bque --version` 确认结果。

> 本地仓库和已发布版本可能共用同一个版本号。`bque update` 只比较版本号，所以即使你的工作区有更新的提交，它也会报“已是最新”——要拿到未发布的改动，请从工作区安装。

---

## 使用指南

### 1. 编译与任务排队执行（`bque run`）
在任意命令前添加 `bque run --` 即可接入全局调度网络：

```powershell
# 基础编译（全局互斥排队 + 默认 Idle 优先级）
bque run -- cargo build --release

# 附带自定义任务描述（在队列状态中直观展示）
bque run --desc "编译 Web 前端" -- cmake --build build

# 限制 CPU 软上限为 50%
bque run --cpu-rate 50 -- cargo nextest run

# 轻量任务（仅占用 25/100 预算，可与其他轻量任务并发）
bque run --weight light --desc "代码检查" -- cargo clippy

# 局部互斥作用域（同一 scope 内即使进入 Yielding 也不并发）
bque run --scope web-build -- cmake --build build

# 自动让槽与看门狗保险丝（非 observer 默认 300s 停滞超时，传 0 关闭；强杀返回 124）
bque run --yield-after 10 --stall-timeout 300 --max-duration 1800 -- cargo nextest run

# 内存保护（Memory Guard）：可选单任务上限（--max-memory / BQUE_MAX_MEMORY）与默认动态宿主机可用内存底线（--min-free-memory / BQUE_MIN_FREE_MEMORY，默认 max(10% 总内存, 1 GiB)，传 0 关闭；触发返回 137）
bque run --max-memory 4G --min-free-memory 2G -- cargo build --release

# 观察者模式（仅在状态中登记并限流，不消耗队列预算）
bque run --observer --desc "开发服务" -- cargo run -q -p xtask -- dev
```

### 2. 纯净跑分保护（`bque bench`）
在完全隔离的干净环境中运行基准性能测试：

```powershell
# 自动挂起后台所有编译任务，提权至 High 优先级运行跑分，退出后自动恢复
bque bench -- python run_benchmarks.py

# 严格绑定至高性能 P 核执行跑分
bque bench --cores p-cores -- cargo bench
```

### 3. 全局队列状态查看（`bque status`）
查看跨项目的所有活动构建与排队状态：

```powershell
bque status
```

输出示例：
```text
╭─ bque • Global Build Queue & Governor ───────────────────────────────────────────────────────────
│  🏃 ACTIVE BUILD LOCK
│     PID 12450 • Compile Engine
│       dir  C:\Projects\game-engine\worktrees\render
│       cmd  cmake --build build --config Release
│       meta Idle · CPU 65% (soft-cap) · held 18s · started 06:40:12
│
│  ⏳ QUEUED WAITERS (1)
│     #1  PID 28312  [   6s] Unit tests
│       dir  C:\Projects\game-engine\worktrees\audio
│       cmd  cargo nextest run --workspace
│       meta queued 06:59:30
│
│  👀 OBSERVERS (1)
│     PID 30121  [10m 33s] dev server
│       dir  C:\Projects\game-engine
│       cmd  cargo run -q -p xtask -- dev
│       meta Idle · CPU 30% (soft-cap) · since 06:50:12
╰──────────────────────────────────────────────────────────────────────────────────────────────────
```

每个任务（持锁者、排队者、观察者）都会带上三行明细：`dir` 工作目录、`cmd` 完整命令行（仅当描述与命令不同时显示）、`meta` 优先级 / CPU 预算 / 已运行时长与启动时刻。同一仓库的多个工作树共用一个全机器队列时，靠 `dir` 就能分辨每个任务到底属于哪个工作树。

如需供自动化脚本解析，可使用 `bque status --json` 输出结构化 JSON。

### 4. 手动暂停与恢复（`bque pause` / `bque resume`）
在进行大型游戏或高负荷实时任务时，一键挂起所有后台构建：

```powershell
bque pause --reason "打游戏免打扰"
# 冻结活跃构建但保留 observer（如 dev server）：
bque pause --keep-observers --reason "交互式分析"
# 完成后恢复：
bque resume
```

### 5. 清理异常残留（`bque clean`）
每条队列记录都绑定到写入它的**进程实例**（PID + 进程创建时间），并靠心跳持续续约，因此记录不会比它的持有者活得更久：

- 持有者已退出时，任何一次 `status` / `run` / `bench` 查询都会立刻清除该记录；
- **PID 被回收**（同一个 PID 已属于另一个无关进程）时，通过创建时间不匹配识别并清除；
- 只有在完全无法查询进程（拒绝访问）时，才退化为按心跳租约判定。

`bque clean` 会立即执行同一套自愈流程，并逐项报告清理结果：

```powershell
bque clean
```

如果队列被某条记录卡死、需要立刻解锁：

```powershell
bque clean --force
```

`--force` 还会强制清除仍然"看起来活着"的锁、跑分与暂停记录。内核互斥量仍是唯一权威：真正在跑的构建不会被打断，被异常放弃的锁会由下一个等待者自动接管。

---

## 项目接入示例

### 在 `justfile` 中使用
```just
# 将日常繁重命令接入 bque
build:
    bque run -- cargo build --all-targets

test:
    bque run -- cargo nextest run

bench:
    bque bench -- cargo bench
```

### 在 PowerShell 脚本中接入与引导提示
```powershell
# 优先使用 bque，未安装时给出指引
if (Get-Command bque -ErrorAction SilentlyContinue) {
    & bque run --desc "服务编译" -- cmake --build build
} else {
    Write-Warning "未检测到 bque，建议安装以实现跨项目编译排队与 CPU 调度保护。"
    Write-Warning "下载地址: https://github.com/pengjiaxusz/bque/releases/latest"
    cmake --build build
}
```

---

## 架构简图

```text
┌────────────────────────────────────────────────────────┐
│                        CLI 命令行                      │
│       bque run  │  bque bench  │  bque status          │
└──────────────────────────┬─────────────────────────────┘
                           │
             ┌─────────────┴─────────────┐
             ▼                           ▼
┌─────────────────────────┐ ┌─────────────────────────┐
│       排队与互斥        │ │        纯净跑分         │
│ - Local\Bque_Build_Lock │ │ - Local\Bque_Bench_Lock │
│ - 崩溃自动恢复(Abandoned)│ │ - NtSuspendProcess 挂起 │
│ - 排队等待者注册与唤醒  │ │ - NtResumeProcess 恢复  │
└────────────┬────────────┘ └────────────┬────────────┘
             │                           │
             └─────────────┬─────────────┘
                           ▼
┌────────────────────────────────────────────────────────┐
│                      资源调度层                        │
│ - SetPriorityClass（Idle / BelowNormal / Normal / High）│
│ - Job Object（JOBOBJECT_CPU_RATE_CONTROL_INFORMATION） │
│ - 动态系统争抢采样调速器（5s 周期自适应调整）           │
│ - CPU 拓扑识别与绑核亲和性（P-Core / E-Core）           │
└────────────────────────────────────────────────────────┘
```

---

## 开源协议

本项目采用双重开源协议授权：
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) 或 http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) 或 http://opensource.org/licenses/MIT)

可按需选择任一协议使用。
