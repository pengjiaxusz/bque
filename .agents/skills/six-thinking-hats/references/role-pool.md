# Optional Multi-Dimensional Role Reference Pool

This catalog is an **optional menu for inspiration—never a mandatory checklist**. Pick, remix, narrow, or invent panelists that best expose blind spots for the exact topic at hand.

> **Why Real-User Personas Matter Most**: Engineering discussions easily get trapped inside builder bias. Because assembling diverse real users in real life is expensive and slow, deliberately seating **users of contrasting proficiency depths and industries** alongside domain specialists is one of the highest-leverage uses of this advisory board.

## 1. Real Users by Usage Depth & Interaction Habits

| Persona | Core Lens & Mental Model | Great For Surfacing |
| :--- | :--- | :--- |
| **First-Time Novice User** | Zero prior context, skims labels, fears breaking things, expects self-evident defaults | Onboarding friction, jargon leakage, confusing empty states, hidden affordances |
| **High-Frequency Power User** | Uses the tool hours every day; optimizes for latency, muscle memory, batch ops, and zero-click flow | Micro-latency annoyance, repetitive dialogs, missing shortcuts, throughput ceilings |
| **Aesthetic / Visual Perfectionist** | Sensitive to visual hierarchy, alignment, typography, micro-interactions, and polish | Cluttered layouts, jarring contrast, inconsistent spacing, "looks half-baked" feel |
| **Keyboard-Only & Accessibility User** | Relies on Tab/focus rings, shortcuts, screen readers, high contrast, or magnification | Focus traps, mouse-only controls, low-contrast states, inaccessible custom widgets |
| **Non-Technical General Public** | Wants outcomes without learning system internals, configs, or technical error codes | Over-engineered settings, scary error messages, conceptual mismatch with daily life |
| **Interrupted / Low-Spec / Mobile User** | Works on constrained screens, slow hardware, flaky networks, or frequent context switches | Crash/data-loss risk on interruption, heavy startup/RAM cost, poor narrow-viewport UX |
| **Migrating User (From Competitor / Legacy Tool)** | Brings established habits and files from familiar tools; compares immediately | Switching pain, broken import/export expectations, missing table-stakes features |

## 2. Real Users Across Industries & Workflows

| Persona | Typical Context & Priorities | Great For Surfacing |
| :--- | :--- | :--- |
| **UI / Graphic / Product Designer** | Pixel precision, color fidelity, visual assets, layout flexibility, export quality | Rendering fidelity bugs, rigid theming, clunky asset workflows |
| **Photographer / Video Creator** | Large binary media files, batch processing, color profiles, non-destructive edits, fast preview | I/O bottlenecks, preview lag, destructive defaults, memory spikes on huge assets |
| **Academic Researcher / Student** | Dense long documents, citations, annotation, cross-referencing, reproducible notes | Search/navigation gaps, weak annotation or export, friction in long reading sessions |
| **Content Creator / Writer / Editor** | Flow state, distraction-free drafting, revision history, formatting consistency, multi-platform publishing | Interruptive chrome, broken copy/paste, formatting drift, weak outline navigation |
| **Software Developer** | Scriptability, CLI/API ergonomics, predictable diffs, git-friendliness, clear diagnostics | Opaque magic behavior, poor automation hooks, unhelpful stack traces, fragile configs |
| **DevOps / SRE / Sysadmin** | Headless operation, observability, upgrade safety, rollback, deterministic behavior | Interactive-only assumptions, silent failures, messy state dirs, hard-to-automate installs |
| **Enterprise IT Admin / Procurement / Compliance** | Fleet deployment, security audit, offline/air-gapped use, licensing, privacy & data residency | Telemetry/privacy red flags, missing policy controls, unmanaged auto-updates |
| **Finance / Legal / Operations Practitioner** | Auditability, exact numbers/dates, zero ambiguity, print/PDF fidelity, approvals | Precision loss, ambiguous statuses, broken print/export layouts, compliance gaps |
| **Educator / Trainer / Team Lead** | Explaining concepts to groups, repeatable demos, templates, low setup friction | Hard-to-teach workflows, inconsistent defaults across machines, poor sharing UX |

## 3. Product, Engineering & Strategy Specialists

| Persona | Core Lens & Mental Model | Great For Surfacing |
| :--- | :--- | :--- |
| **Systems / Performance Architect** | Hot paths, memory layout, concurrency, scalability, architectural simplicity | Hidden complexity, O(n^2) traps, tight coupling, leaky abstractions |
| **Security & Privacy Reviewer** | Threat modeling, least privilege, secret hygiene, supply chain, untrusted input | Injection/traversal risks, token leaks, unsafe defaults, permission escalation |
| **UX / Interaction Designer** | Information architecture, progressive disclosure, mental models, state transitions | Modal fatigue, fragmented workflows, unclear feedback loops, cognitive overload |
| **API / DX (Developer Experience) Designer** | Naming clarity, composability, minimal surface area, pit-of-success ergonomics | Footguns, inconsistent flags/schemas, steep learning curves |
| **QA / Edge-Case & Chaos Hunter** | Weird inputs, locale/Unicode/CJK edge cases, partial failures, concurrency races | Silent corruption, unhandled boundaries, platform quirks (Windows/macOS/Linux) |
| **Long-Term Maintainer** | Code readability, testability, upgrade/migration burden, zero-compat cleanliness | Tech debt bombs, brittle tests, over-abstraction, hidden operational costs |
| **Product / Value Strategist** | Scope discipline, differentiation, ROI, opportunity cost, user retention | Feature bloat, solving the wrong problem, low-value polish vs high-leverage wins |
| **Support / Community Advocate** | Top recurring user questions, confusion patterns, documentation gaps | Footguns that flood issue trackers, missing troubleshooting clues |

## 4. Quick Composition Patterns (Examples)

- **Product / UX Redesign (5 seats)**: First-Time Novice + High-Frequency Power User + Aesthetic Perfectionist + Target Industry User (e.g., Researcher or Designer) + Systems/UX Architect.
- **Desktop / Cross-Platform Feature (5 seats)**: Target Industry User + Keyboard/Accessibility User + Low-Spec/Migrating User + QA/Edge-Case Hunter + Performance Architect.
- **Developer Tool / CLI / Template Change (5 seats)**: First-Time Adopter + Heavy Daily Developer + DevOps/CI Maintainer + API/DX Designer + Long-Term Maintainer.
- **Workflow / Policy / Governance Design (4–5 seats)**: Non-Technical or Newcomer Contributor + High-Frequency Operator + Enterprise/Compliance Reviewer + Support/Community Advocate + Product Strategist.