# DECEMBER_IMPLEMENTATION.md: Unified Vue 3 + Vite Stack, Mobile-First UI Cohesion, Autonomous Crash Recovery, Zirky SRE AI (MCP), Cloudflare Telemetry & Path-Based Multiplexing

**Project**: Zircon (Minecraft Client & Server Platform)  
**Target Milestone**: v1.0.0 Release Hardening & UEC Business Model Alignment  
**Date**: December 2026  
**Status**: Ready for Implementation  

---

## 1. Executive Architecture Overview & Open-Core Business Flywheel

This master implementation plan details the architectural specifications, concrete Rust/Vue/Vite/TypeScript implementations, and deployment workflows for our pre-release platform updates.

Once Pillar 1 lands, Zircon's entire application stack simplifies cleanly down to **Rust (Tauri v2 + Axum)** on the backend and **Vue 3 + Vite + Tailwind CSS** on the frontend across both the Desktop Launcher and the Server Manager:

1. **Unified Vue 3 + Vite Server UI, Mobile-First Responsive Overhaul & Visual Cohesion Pass**: Replacing `zircon-server`'s 7,305-line compiled `render.js` + 13 global `js/*.js` scripts with proper Vue 3 + Vite SFCs sharing design tokens with `zircon-launcher/ui`, making the server dashboard genuinely mobile-friendly, and bundling a dedicated Break Cleanup & Visual Drift Sweep.
2. **Autonomous Watchdog & Circuit Breaker Engine**: Real-time crash detection, safe self-healing (stale lock clearing, zombie port pruning, OOM detection), and exponential backoff to eliminate infinite boot loops.
3. **Zirky SRE AI Agent (MCP-Powered)**: An in-daemon Model Context Protocol (MCP) server delivering sandboxed, structured tools (`get_crash_summary`, `toggle_mod`, `query_modrinth`, `patch_config`) to diagnose and autonomously resolve Minecraft mod conflicts, driven by a multi-provider harness (OpenAI, Anthropic, DeepSeek, Local Ollama, and Zircon Cloud).
4. **Privacy-First Edge Telemetry & Crash Reporting**: A high-performance, GDPR-compliant telemetry pipeline using Cloudflare Workers, D1 (SQLite), and R2 Object Storage, paired with client-side zero-PII path/secret scrubbing.
5. **In-App Rich Mod Discovery & Zirky Thematic Modpack Architect**: Rich screenshot carousels and full markdown documentation in an accordion dropdown (lazy-loaded on click with a spinner to maintain instant `<50ms` search), paired with an LLM-driven modpack curator capable of building curated server modpacks from natural language prompts.
6. **Single-Port Path-Based Multiplexer (`mc.example.com/survival`) & Shareable Invite Links**: Eliminating confusing per-server ports (`:25566`, `:25567`, `:25568`) from the user-facing UX so admins only ever open port `25565` (and `443` for HTTPS) while spawning near-infinite servers routed by clean URL paths (`mc.example.com/survival`) with a 1-click **"Share Link with Friends"** workflow.

### 1.1 The Open-Core Business Strategy
* **Zircon Server (Free & Open Source)**: Serves as the zero-barrier community on-ramp and open testing ground. Power users, modpack developers, and self-hosters use it locally with complete feature parity (including Zirky and the path-based multiplexer).
* **Zircon Cloud (High-Margin Paid SaaS)**: Converts self-hosted users who want 24/7 world accessibility without hardware management, port-forwarding, or electricity costs into paid subscribers ($5.99/mo Starter, $9.99/mo Pro, $1.00/mo Pause World).

```
┌────────────────────────────────────────────────────────────────────────────────────────┐
│                     UNIFIED FRONTEND STACK (VUE 3 + VITE + TAILWIND)                   │
│                                                                                        │
│  ┌────────────────────────────────────┐   ┌─────────────────────────────────────────┐  │
│  │   Zircon Launcher UI (Tauri v2)    │   │   Zircon Server UI (Axum + rust-embed)  │  │
│  │  - Shared Tokens & Components      │   │  - Mobile-First Drawer & Card Tables    │  │
│  │  - Zirky Drawer & Mod Discovery    │   │  - Console, Mods, Files, Share Links    │  │
│  └─────────────────┬──────────────────┘   └────────────────────┬────────────────────┘  │
└────────────────────┼───────────────────────────────────────────┼───────────────────────┘
                     │ Tauri IPC / HTTPS                         │ HTTPS + WebSocket
┌────────────────────▼───────────────────────────────────────────▼───────────────────────┐
│                                ZIRCON SERVER DAEMON (RUST / AXUM)                      │
│                                                                                        │
│  ┌────────────────────────┐   ┌───────────────────────────┐   ┌─────────────────────┐  │
│  │   Path Multiplexer     │   │     In-Daemon MCP Server  │   │  Zirky AI Engine    │  │
│  │  (Port 25565 Only!)    │   │    (Sandboxed SRE Tools)  │◄──┤  (DeepSeek-V4-Flash │  │
│  │  /:slug -> instance    │   │  - Read/parse crash logs  │   │   BYOK / Cloud)     │  │
│  └───────────┬────────────┘   │  - Modrinth/Curse catalog │   └─────────────────────┘  │
│              │                │  - Safe toggle .jar files │                            │
│  ┌───────────▼────────────┐   │  - Thematic set validation│                            │
│  │   Watchdog & Circuit   │   └───────────────────────────┘                            │
│  │        Breaker         │                                                            │
│  └───────────┬────────────┘                                                            │
│              ▼                                                                         │
│   ┌─────────────────────┐                                                              │
│   │ Minecraft Server(s) │  (Bound on internal loopback ports only — hidden from user)  │
│   │ Subprocesses (JVM)  │                                                              │
│   └─────────────────────┘                                                              │
└───────────────────────────┬────────────────────────────────────────────────────────────┘
                            │ Sanitized HTTPS Telemetry & Crash Dumps
                            ▼
┌────────────────────────────────────────────────────────────────────────────────────────┐
│                      CLOUDFLARE EDGE (telemetry.zirconmc.net)                          │
│                                                                                        │
│       ┌──────────────────────┐                ┌──────────────────────┐                 │
│       │ Cloudflare D1 (SQL)  │                │ Cloudflare R2 Bucket │                 │
│       │ - Daily Active Users │                │ - Sanitized Full     │                 │
│       │ - Crash Signatures   │                │   Crash Payloads     │                 │
│       └──────────────────────┘                └──────────────────────┘                 │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Pillar 1: Unified Vue 3 + Vite Server UI, Mobile-First Design & Visual Cohesion Pass

### 2.1 Why Consolidate onto Rust + Vue 3 + Vite First
Currently, `zircon-launcher/ui` uses modern Vue 3 Single File Components (`.vue`) with Vite and Tailwind, while `zircon-server/assets/web/` uses a bespoke pre-compiled runtime setup (`vue.runtime.global.prod.js`, 13 global `js/*.js` files mutated onto `window.zirconApp`, a 7,305-line generated `js/render.js`, and 29 hardcoded `include_str!` routes in `crates/zircon-server/src/web/app.rs`).

Migrating `zircon-server`'s dashboard to Vue 3 + Vite **before** implementing Zirky Remediation Drawers, Rich Mod Discovery, and Share Link modals gives us:
1. **One Unified Tech Stack**: Everything across the entire project is simply **Rust (Tauri / Axum) + Vue 3 + Vite + Tailwind**.
2. **Zero Visual Drift via Shared Design Tokens**: Both `zircon-launcher/ui` and `zircon-server/ui` share the same Cyber-Obsidian CSS variables (`--color-bg`, `--color-accent`, `.z-card`, `.z-btn-accent`, `.z-alert-*`), Tailwind config, and reusable components (`ConfirmModal`, `ZirkyRemediationDrawer`, Rich Mod Details accordion, Console terminal).
3. **Strict CSP Preserved (`script-src 'self'`)**: Vite pre-compiles all `.vue` templates at build time, so no runtime template compiler or `unsafe-eval` is ever needed.
4. **Clean Rust Binary Embedding**: Replacing the 29 manual `include_str!` arms in `web/app.rs` with `rust-embed` (or `include_dir`) pointing at `crates/zircon-server/ui/dist/` automatically serves hashed Vite bundles (`/assets/*` with immutable cache headers) and pairs seamlessly with `vite dev` HMR proxying `/api` and `/ws` during development.
5. **Already CI-Ready**: `.github/workflows/build.yml` already installs Node 20 and runs `npm ci && npm run build` before `cargo build --release -p zircon-server`.

### 2.2 Shared `@zircon/ui` Component Library, Dexter UI Integration & Dev-Only Playground
Although `shared/design-system/` (`tokens.css`, `components.css`) already exists, CSS classes alone do not stop one-off Tailwind utility overrides from drifting between views. We upgrade `shared/design-system/` into a real **TypeScript-checked Vue + Tailwind UI package** (`shared/ui/`, aliased as `@zircon/ui` in both Vite configs, validated with `vue-tsc --noEmit && vite build`), directly reusing proven architecture and components from **`C:/Users/dwinslow/Documents/Dexter_Controller_Project/app/src`**:

#### 2.2.1 Direct Code Reuse & Integration from Dexter (`Dexter_Controller_Project/app/src`)
| Source File | Target in `@zircon/ui` | What We Reuse & Why It Elevates Zircon |
| :--- | :--- | :--- |
| `.../app/src/assets/theme.css` | `shared/ui/tokens.css` & `glass.css` | Specular glassmorphism (`.glass-panel`, `.glass-panel-elevated`, `.glass-pill`, `.glass-btn`), `--selected-surface` + `--selected-shadow` backlit rims, configurable `--glass-tint-val` / `--glass-blur-val`, tactile `scale(0.97)` active press, and `.tabular-nums` so live TPS/CPU/RAM counters never jitter. |
| `.../app/src/composables/useTheme.ts` | `shared/ui/composables/useTheme.ts` | `hexToHsl`, `hslToRgbStr`, and YIQ luminance contrast checking (`getContrastTextColor`) plus harmonic HSL skew accents (`--accent-skew-1/2/deep`) so custom user accent colors always remain legible. |
| `.../app/src/components/GlassSlider.vue` | `shared/ui/components/ZSlider.vue` | Frosted capsule rail + glowing fill + floating tactile thumb wrapping a native `<input type="range">` for accessibility—replaces inconsistent native RAM/scale sliders across Launcher and Server Settings. |
| `.../app/src/components/AmbientBackground.vue` | `shared/ui/components/ZAmbientCanvas.vue` | Merges Dexter's `waves` (layered SVG fluid ribbons), `orbs`, `shapes` (floating 3D geometry), and `.glass-ambient-veil` engines with Zircon's existing `voxel-wave` canvas, `custom-wallpaper`, and `gameRunning` / `document.hidden` auto-pause (`ZirconBackground.vue`). |
| `.../app/src/App.vue` (lines 501–618, 90–119) | `ZPaneTransition.vue` & `ZStageTransition.vue` | Spatial card choreography (`is-parted`, `stage-drop`, `pane-forward`/`pane-back`, `cardContentBlurOut` at 72%–100%), the outer-pane `transform`-only rule that keeps child `backdrop-filter` sharp mid-slide, and URL query-param hooks for `capture_screenshots.py`. |
| `.../app/src/components/ProfilePillBar.vue` & `AppearanceSettingsModal.vue` | Header pill pattern & Glass Appearance controls | Compact pill-bar status indicators and live glass tint/blur/background-engine customization controls. |
| `.../app/package.json` | `shared/ui`, `zircon-launcher/ui`, `zircon-server/ui` | Adopts `vue-tsc --noEmit && vite build` and clean `composables/` separation instead of 1,000–4,200-line monolithic `.vue` files. |

#### 2.2.2 Core `@zircon/ui` Primitives
* **Shared Tailwind Preset (`shared/ui/tailwind.preset.js`)**: Single source of truth for Cyber-Obsidian surface tokens (`bg`, `sidebar`, `card`, `well`, `edge`, `accent`, `accent-bright`, `danger`), radii, and typography—consumed by both `crates/zircon-launcher/ui` and `crates/zircon-server/ui`.
* **Canonical Vue Primitives (`shared/ui/components/`)**:
  * `ZButton.vue` (`primary` | `ghost` | `danger`, consistent sizes, spinner state, `scale(0.97)` compression, and Cyan accent discipline).
  * `ZCard.vue` & `ZWell.vue` (specular top highlight, live glass blur, enforces max 2 surface nesting levels).
  * `ZSlider.vue` (ported from Dexter's `GlassSlider.vue`) & `ZAmbientCanvas.vue` (Dexter + Zircon background engines).
  * `ZBadge.vue` (separates neutral/brand loader pills from semantic `Online` / `Warning` / `Error` status pills).
  * `ZInput.vue` & `ZSelect.vue` (eliminates mismatched dropdown heights and right-edge arrow misalignment).
  * `ZModal.vue`, `ZDrawer.vue`, `ZPaneTransition.vue`, & `ZStageTransition.vue` (spatial sliding cards, mobile bottom-sheet / slide-over drawers, and `reduce-motion` support built-in).
  * Shared domain widgets: `ZModCard.vue`, `ZRichModDetails.vue`, and `ZirkyRemediationDrawer.vue`.

#### 2.2.3 Build-in-Playground First $\rightarrow$ Visual Rebuild Workflow (Launcher Done; Server Port Ready)
To eliminate guesswork and prevent regressions while polishing visuals:
1. **Stage 1 — Port & Polish Inside `/playground` (`shared/ui/playground/PlaygroundView.vue`) [DONE]**:
   * Mounted when `import.meta.env.DEV` is true (zero production bundle cost).
   * Validates `@zircon/ui` primitives (`ZAmbientCanvas`, `ZBadge`, `ZButton`, `ZCard`, `ZDrawer`, `ZInput`, `ZModal`, `ZPaneTransition`, `ZSelect`, `ZSlider`, `ZStageTransition`, `ZWell`) and `useTheme` presets/tokens.
2. **Stage 2a — Launcher Visual Rebuild (`crates/zircon-launcher/ui/`) [DONE]**:
   * **Established Visual & Motion Standards to Mirror in `crates/zircon-server/ui/`**:
     * **Dark-Only Cyber-Obsidian**: Light mode (`theme-light`) is intentionally disabled for now; default ambient engine is `'cyber-orbs'`.
     * **2-Zone Card Anatomy**: Server/Instance/Discovery/Skin cards use a clean unobstructed top media/monogram zone (`h-32`–`h-36`) + frosted lower `.z-card` body (`p-3.5`) with subtle divider footer—no text overlaid directly across artwork and **zero `border-dashed` rules** anywhere.
     * **Controls, Popovers & Modals**: `.z-input`, `.z-select`, and `.z-textarea` share `.z-segmented-track`'s recessed translucent look (`rgb(var(--color-well-rgb) / 0.55)`); `.z-popover-glass` uses `0.97` opacity with parent stacking context >= content (`z-40`); `.z-modal-dialog` uses deep obsidian glass (`0.92`) with `<Teleport to="body">` so modals never clip behind sidebars; `<select>` `<option>` backgrounds are explicitly dark.
     * **Theme-Dynamic Accent Tokens**: Use `--color-accent`, `--color-accent-bright`, and `var(--color-accent-glow)` instead of hardcoded `cyan-*` / `slate-*` classes.
     * **Glass-Safe Pure-`transform` Transitions**: Outer panes and `.z-view-stage` pieces (`z-piece-top/left/right/bottom`, `z-card-stagger`) animate **`transform` only** (zero `opacity` or `filter: blur` on outer glass shells so Chromium preserves `backdrop-filter`). Avoid `<Transition mode="out-in">` around multi-branch `<KeepAlive>` views and keep every view component single-root so fallthrough stage classes apply cleanly.
3. **Stage 2b — Server Web App (`crates/zircon-server/ui/`) [NEXT UP IN NEW CONTEXT]**:
   * **Drill-Downs (`pane-forward` / `pane-back`)**: `Files` $\rightarrow$ Text Editor, `Mods` $\rightarrow$ Rich Mod Details, `Crash` $\rightarrow$ Zirky Remediation $\rightarrow$ Console, and `Players`/`Backups` detail inspection slide smoothly in-place instead of stacking modals.
   * **Stage Wizards (`stage-drop`)**: Create/Import/Clone Server and Appearance customization drop cleanly over parted panes.
   * **Result**: Specular frosted glass floating over living ambient waves/orbs, jitter-free `.tabular-nums` telemetry, and smooth spatial continuity give Zircon a cohesive, unmistakable flagship feel across both Launcher and Server Manager.

### 2.3 Mobile-First Responsive Server Dashboard Architecture
Today, `crates/zircon-server/assets/web/js/render.js` keeps `<aside class="w-64 z-sidebar">` permanently visible on every viewport (`custom.css` only narrows it to `13rem` / `208px` under `960px`), leaving barely ~180px for the entire dashboard on phones. The new Vue + Vite layout fixes mobile from the ground up:

* **Collapsible Mobile Instance Drawer (`< md`)**:
  * Desktop (`md:` and up): Persistent `w-64` sidebar listing server instances, Start/Stop/Restart actions, and Create/Import buttons.
  * Mobile (`< md`): Sidebar hidden (`hidden md:flex`); top header shows a hamburger button + active instance pill (`Survival SMP • Online`) that opens a full-height slide-over drawer with backdrop blur.
* **Thumb-Friendly Navigation**:
  * Replace horizontal-scrolling desktop header tabs with a clean responsive top bar on desktop and a sticky bottom tab bar (or compact 2-row nav) on `< sm` screens with `min-h-[44px]` touch targets for the highest-frequency mobile actions (**Console**, **Mods**, **Players**, **Stats**, **Settings**).
* **Responsive Card Lists for Dense Tables (`Files`, `Players`, `Backups`, `Mods`)**:
  * Render full sortable tables on `md:block` and clean stacked mobile cards (`md:hidden`) so filenames, actions, and statuses never clip horizontally.
* **Bottom-Sheet Modals**:
  * Render dialogs (`Create Server`, `File Editor`, `Zirky Crash Drawer`) as bottom sheets on mobile (`items-end sm:items-center`) bounded by `max-h-[90dvh]`.
* **Mobile-Ready Public Invite Pages (`GET /:slug`)**:
  * Friends tapping `mc.example.com/survival` in Discord/iMessage on their phone get the same responsive Cyber-Obsidian shell with server banner, live player count, and `zircon://join/...` deep link.

### 2.4 Bundled Break Cleanup & Visual Drift Sweep
Because migrating the Server Manager to Vue + Vite will naturally surface layout bugs alongside existing visual drift in `zircon-launcher/ui`, we bundle a **dedicated full-day UI Polish & Bug-Fix Pass** directly into this pillar:

* **Accent Color Discipline**: Eliminate clashing bright Modrinth-green buttons/badges in the Server Mods view (`Modrinth`, `Mods`, `Search`, `Both/Client/Server` pills) — keep brand icons their native colors, but keep all primary CTAs and active pills in **Zircon Cyan (`#47d2c9`)**. Reserve green/amber/red strictly for live status (`Online`, `Warning`, `Incompatible/Error`).
* **Fix Data & State Formatting Bugs**:
  * Fix `Invalid Date Invalid Date` in the `Files` table, show `—` instead of `0 B` for directories, and render proper file/archive icons for `.jar` files.
  * Fix false-positive red `INCOMPATIBLE` badges on matching Fabric/NeoForge mods in `Installed Mods`.
  * Fix `0 B / 0 B` memory/storage fallback readouts on the `System Stats` view.
* **Fix Launcher Settings & Over-Carding (`SettingsView.vue`)**:
  * Fix the horizontally clipped category pills (`All Settings | Keybinds | Performance | Display | ...` getting cut off mid-icon) by wrapping or using clean tabs.
  * Flatten 3–4x nested bordered containers (max 2 levels: outer card → inner well/row), align mismatched `<select>` widths/arrows, and move `Last Played Minecraft Log` into its own tab/drawer so Settings isn't split against a huge empty dark column.
* **Port-Jargon Removal**: Hide internal/external raw ports from normal user-facing server cards and settings forms in favor of path-based links (`mc.example.com/survival`).

---

## 3. Pillar 2: Crash Detection & Watchdog Circuit Breaker

### 3.1 Problem Analysis & Failure Modes
Currently, `crates/zircon-server/src/process/manager.rs` logs unexpected exits but leaves the server terminated in an offline state. Uncontrolled automatic restarts cause "death spirals" (infinite restart loops that exhaust CPU, fill disks with crash logs, and lock server ports).

The watchdog must detect and differentiate three failure classes:
1. **Fast Boot Crash (< 60s from spawn)**: Mod incompatibilities, duplicate classes, Mixin transformer errors, missing libraries, or invalid JVM flags.
2. **Runtime Crash (Normal Tick Failure)**: Ticking entities, corrupt chunk data (NBT errors), or dimension unload failures occurring during active gameplay.
3. **Tick Freeze / Hang**: JVM deadlock or infinite loop where the process remains alive but stops ticking. Minecraft's internal watchdog exits with `max-tick-time` after 60 seconds.

### 3.2 Circuit Breaker State Machine
We introduce a sliding-window frequency monitor to prevent boot loops:
* **Window Duration**: 10 minutes (`600s`).
* **Max Allowed Boot Crashes**: 3 within the window.
* **Backoff Policy**: Attempt 1: 3s; Attempt 2: 15s; Attempt 3: 45s.
* **Circuit Trip Condition**: If $\ge 3$ boot crashes occur within 10 minutes, the watchdog trips the circuit breaker, sets the instance state to `CrashedNeedsIntervention`, and invokes Zirky AI.

```
       [Normal Running]
              │
              │ Abnormal Exit (code != 0 || !stop_requested)
              ▼
    [Evaluate Crash Window]
         │          │
         │ < 3 in   │ >= 3 in 10m
         │ 10m      │
         ▼          ▼
   [Tier 1 Auto-    [CIRCUIT BREAKER TRIPPED]
    Self-Healing]   - Halt restarts
         │          - State: CrashedNeedsIntervention
         ▼          - Broadcast WebSocket: server:crashed
   [Exponential     - Trigger Zirky Remediation Prompt
    Backoff Boot]
```

### 3.3 Safe Self-Healing Sequence (Tier 1)
Before triggering any automated reboot, the watchdog executes these deterministic recovery steps:
1. **Stale Lock Cleanup**: Removes `world/session.lock` if the process terminated abnormally (orphaned locks prevent Minecraft from booting).
2. **Port Release Check**: Verifies that loopback port `127.0.0.1:mc_port` is completely released by the operating system before re-spawning the JVM.
3. **Out-of-Memory (OOM) Inspection**: Scans the tail of `logs/latest.log` for `java.lang.OutOfMemoryError`. If detected, immediate reboot is aborted because re-running with identical heap allocation will deterministically fail.

### 3.4 Rust Implementation in `zircon-server`

#### 3.4.1 File: `crates/zircon-server/src/process/watchdog.rs`
```rust
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use tracing::{error, info, warn};

const CRASH_WINDOW_SECS: u64 = 600;
const MAX_CRASHES_IN_WINDOW: usize = 3;
const FAST_BOOT_THRESHOLD_SECS: u64 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchdogAction {
    RestartImmediate { delay: Duration },
    TripCircuitBreaker { reason: String, crash_file: Option<PathBuf> },
}

#[derive(Debug)]
pub struct WatchdogCircuitBreaker {
    crash_history: VecDeque<Instant>,
    instance_dir: PathBuf,
}

impl WatchdogCircuitBreaker {
    pub fn new(instance_dir: PathBuf) -> Self {
        Self {
            crash_history: VecDeque::new(),
            instance_dir,
        }
    }

    pub fn record_crash(&mut self, runtime: Duration) -> WatchdogAction {
        let now = Instant::now();
        self.crash_history.push_back(now);

        // Prune entries older than the sliding window
        while let Some(&first) = self.crash_history.front() {
            if now.duration_since(first).as_secs() > CRASH_WINDOW_SECS {
                self.crash_history.pop_front();
            } else {
                break;
            }
        }

        let is_fast_boot = runtime.as_secs() < FAST_BOOT_THRESHOLD_SECS;

        // Check for Out Of Memory in latest log
        if self.detect_oom() {
            return WatchdogAction::TripCircuitBreaker {
                reason: "Server ran out of JVM heap memory (OutOfMemoryError)".to_string(),
                crash_file: self.find_latest_crash_report(),
            };
        }

        if self.crash_history.len() >= MAX_CRASHES_IN_WINDOW && is_fast_boot {
            WatchdogAction::TripCircuitBreaker {
                reason: format!(
                    "Boot loop detected: server crashed {} times in {} minutes",
                    self.crash_history.len(),
                    CRASH_WINDOW_SECS / 60
                ),
                crash_file: self.find_latest_crash_report(),
            }
        } else {
            let delay = match self.crash_history.len() {
                1 => Duration::from_secs(3),
                2 => Duration::from_secs(15),
                _ => Duration::from_secs(45),
            };

            // Perform Tier 1 self-healing
            self.clean_stale_locks();

            WatchdogAction::RestartImmediate { delay }
        }
    }

    pub fn reset_window(&mut self) {
        self.crash_history.clear();
    }

    fn clean_stale_locks(&self) {
        let lock_path = self.instance_dir.join("world").join("session.lock");
        if lock_path.is_file() {
            if let Err(e) = std::fs::remove_file(&lock_path) {
                warn!("Failed to clear orphaned session.lock: {e}");
            } else {
                info!("Watchdog successfully pruned stale world/session.lock");
            }
        }
    }

    fn detect_oom(&self) -> bool {
        let log_file = self.instance_dir.join("logs").join("latest.log");
        if !log_file.is_file() {
            return false;
        }
        if let Ok(content) = std::fs::read_to_string(log_file) {
            let tail = if content.len() > 10000 {
                &content[content.len() - 10000..]
            } else {
                &content
            };
            return tail.contains("java.lang.OutOfMemoryError");
        }
        false
    }

    pub fn find_latest_crash_report(&self) -> Option<PathBuf> {
        let crash_dir = self.instance_dir.join("crash-reports");
        if !crash_dir.is_dir() {
            return None;
        }
        let mut entries: Vec<PathBuf> = std::fs::read_dir(crash_dir)
            .ok()?
            .filter_map(|e| e.ok().map(|p| p.path()))
            .filter(|p| p.extension().map_or(false, |ext| ext == "txt"))
            .collect();
        entries.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
        entries.pop()
    }
}
```

#### 3.4.2 Integration into `crates/zircon-server/src/process/manager.rs`
Update the supervisor monitor task to execute watchdog remediation when an unexpected exit occurs:
```rust
// Inside process exit monitor loop:
let runtime = start_time.elapsed().unwrap_or_default();
if !stop_requested && code != 0 {
    let action = watchdog.lock().await.record_crash(runtime);
    match action {
        WatchdogAction::RestartImmediate { delay } => {
            console.accept(format!(
                "[watchdog] Abnormal termination detected (code {code}). Restarting in {}s...",
                delay.as_secs()
            ));
            tokio::time::sleep(delay).await;
            let _ = self_clone.start().await;
        }
        WatchdogAction::TripCircuitBreaker { reason, crash_file } => {
            console.accept(format!(
                "[watchdog] CIRCUIT BREAKER TRIPPED: {reason}. Automatic restarts halted."
            ));
            let event = serde_json::json!({
                "type": "server:crashed",
                "instanceId": context.instance_id,
                "exitCode": code,
                "reason": reason,
                "crashReportPath": crash_file.map(|p| p.to_string_lossy().to_string())
            });
            event_bus.broadcast(event);
        }
    }
}
```

---

## 4. Pillar 3: Zirky AI — Autonomous SRE Agent (MCP Architecture)

### 4.1 Architectural Foundation: Why MCP over CLI in 2026
In 2026, raw CLI harnesses for AI agents managing game servers present severe risks:
1. **Unbounded Shell Injection**: An LLM with shell access can accidentally execute destructive recursive file operations or PowerShell scripts that damage the host.
2. **Brittle String Parsing**: Output strings vary across Windows PowerShell, Linux Bash, and macOS Zsh.
3. **Ecosystem Compatibility**: Building the SRE toolset as an **in-daemon Model Context Protocol (MCP)** server allows:
   - Zircon's native Zirky AI to call the tools over an in-memory JSON-RPC channel.
   - Power users to link external MCP clients (Claude Code, Cursor, Antigravity, ChatGPT Desktop) directly to their local Zircon server.

### 4.2 In-Daemon MCP Tool Definitions
The MCP server exposes six sandboxed, strictly typed tools:

| MCP Tool Name | Parameters | Description |
| :--- | :--- | :--- |
| `get_crash_summary` | `instance_id: string` | Parses `crash-reports/` and `logs/latest.log`, extracting the culprit mod, exception class, and Mixin stack. |
| `list_instance_mods` | `instance_id: string` | Returns all `.jar` and `.jar.disabled` files with versions, hashes, and loader targets. |
| `query_modrinth_meta` | `mod_id: string, mc_version: string, loader: string` | Resolves latest compatible versions and detects known dependency conflicts. |
| `toggle_mod_status` | `instance_id: string, filename: string, enable: bool` | Renames `.jar` $\leftrightarrow$ `.jar.disabled` with state journaling for rollbacks. |
| `patch_config_file` | `instance_id: string, file_path: string, diff: string` | Safely applies diffs to TOML/JSON/YAML configuration files with `.bak` backups. |
| `verify_server_boot` | `instance_id: string, timeout_seconds: number` | Runs a headless dry-run boot to confirm the server binds loopback successfully without crashing. |

### 4.3 Core Implementation: `crates/zircon-server/src/ai/mcp.rs`
```rust
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use zircon_core::model::InstanceConfig;

#[derive(Debug, Serialize, Deserialize)]
pub struct McpToolCall {
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct McpToolResult {
    pub success: bool,
    pub data: Value,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedCrashReport {
    pub error_type: String,
    pub primary_culprit_mod: Option<String>,
    pub suspected_mods: Vec<String>,
    pub stack_trace_summary: String,
    pub mixin_class: Option<String>,
}

pub struct ZirconMcpTools {
    data_dir: PathBuf,
    client: reqwest::Client,
}

impl ZirconMcpTools {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            client: reqwest::Client::builder()
                .user_agent("Zircon-SRE-Agent/1.0")
                .build()
                .unwrap(),
        }
    }

    /// Tool: get_crash_summary
    pub async fn get_crash_summary(&self, instance_id: &str) -> Result<ParsedCrashReport, String> {
        let instance_dir = self.data_dir.join("instances").join(instance_id).join("server");
        let crash_dir = instance_dir.join("crash-reports");

        if !crash_dir.is_dir() {
            return Err("No crash-reports directory found for this instance.".to_string());
        }

        // Get latest crash report
        let mut files: Vec<PathBuf> = std::fs::read_dir(&crash_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok().map(|e| e.path()))
            .filter(|p| p.extension().map_or(false, |ext| ext == "txt"))
            .collect();
        files.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());

        let latest = files.pop().ok_or("No crash report files found.")?;
        let content = std::fs::read_to_string(&latest).map_err(|e| e.to_string())?;

        Ok(self.parse_crash_content(&content))
    }

    fn parse_crash_content(&self, text: &str) -> ParsedCrashReport {
        let mut culprit = None;
        let mut suspected = Vec::new();
        let mut mixin_class = None;
        let mut error_type = "Unknown".to_string();

        for line in text.lines() {
            let line_trim = line.trim();
            if line_trim.starts_with("org.spongepowered.asm.mixin.") {
                error_type = "Mixin Conflict".to_string();
                if line_trim.contains("in class") {
                    mixin_class = line_trim.split("in class").nth(1).map(|s| s.trim().to_string());
                }
            } else if line_trim.contains("java.lang.NoSuchMethodError") {
                error_type = "Incompatible Mod API / Dependency Version Mismatch".to_string();
            } else if line_trim.contains("Suspected Mod:") || line_trim.contains("Suspected Mods:") {
                let parts: Vec<&str> = line_trim.split(':').collect();
                if parts.len() > 1 {
                    culprit = Some(parts[1].trim().to_string());
                }
            }
        }

        ParsedCrashReport {
            error_type,
            primary_culprit_mod: culprit,
            suspected_mods: suspected,
            stack_trace_summary: text.lines().take(50).collect::<Vec<&str>>().join("\n"),
            mixin_class,
        }
    }

    /// Tool: toggle_mod_status
    pub fn toggle_mod_status(&self, instance_id: &str, filename: &str, enable: bool) -> Result<String, String> {
        let mods_dir = self.data_dir.join("instances").join(instance_id).join("server").join("mods");
        let base_name = filename.trim_end_matches(".disabled");
        
        let src = if enable {
            mods_dir.join(format!("{base_name}.disabled"))
        } else {
            mods_dir.join(base_name)
        };

        let dst = if enable {
            mods_dir.join(base_name)
        } else {
            mods_dir.join(format!("{base_name}.disabled"))
        };

        if !src.exists() {
            return Err(format!("Source mod file not found: {:?}", src));
        }

        std::fs::rename(&src, &dst).map_err(|e| format!("Failed to toggle mod: {e}"))?;
        Ok(format!("Successfully toggled {} to enabled={}", base_name, enable))
    }

    /// Tool: query_modrinth_meta
    pub async fn query_modrinth_meta(&self, slug: &str, mc_version: &str, loader: &str) -> Result<Value, String> {
        let url = format!(
            "https://api.modrinth.com/v2/project/{slug}/version?game_versions=[\"{mc_version}\"]&loaders=[\"{loader}\"]"
        );
        let resp = self.client.get(&url).send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("Modrinth API returned status {}", resp.status()));
        }
        let data: Value = resp.json().await.map_err(|e| e.to_string())?;
        Ok(data)
    }
}
```

### 4.4 Multi-Provider AI Harness
In `crates/zircon-launcher/src/ai/provider.rs`, Zirky supports three authentication avenues:
1. **BYOK (Bring Your Own Key)**: User supplies their API key in Settings (`OpenAI`, `Anthropic`, `DeepSeek`, or `OpenRouter`). The key is stored locally in secure OS credentials storage (Windows Credential Manager / macOS Keychain / Linux SecretService).
2. **Zircon Cloud AI**: Users with active Zircon accounts log in via Better-Auth. Requests are proxied through `cloud/control-plane` with managed token quotas.
3. **Local Offline Inference**: Zero-cost, 100% private SRE diagnostics via local Ollama instances (`http://127.0.0.1:11434/v1`).

### 4.5 Frontend UI: Zirky 1-Click Remediation Drawer
* **Mascot Trigger**: When `server:crashed` fires, `ServersView.vue` displays a sliding banner:
  > *"Server crashed on boot. Zirky found a Mixin conflict between Sodium and an outdated shader mod. [Fix with Zirky] [Inspect Logs]"*
* **Remediation Modal (`ZirkyRemediationDrawer.vue`)**:
  - Displays plain-language root cause.
  - Lists proposed automated steps (e.g. `Disable iris-mc1.20-1.6.4.jar`, `Update to 1.7.0`).
  - Contains **"Apply Fix & Reboot"** button with a progress stepper.
  - One-click **"Revert Changes"** button if the new configuration does not boot.

---

## 5. Pillar 4: Privacy-First Telemetry & Crash Reporting

### 5.1 Privacy Architecture & GDPR Compliance
The Minecraft community is notoriously vigilant regarding background network activity. A silent, non-disclosed telemetry collector risks being branded as spyware.

**The Solution: Default-ON with Transparent First-Run Notice**:
* On first launch, a non-blocking notification banner appears:
  > *"Help make Zircon better! We collect anonymous crash reports and basic hardware specs to fix bugs. No personal data or IP addresses are stored. [Got it!] [Settings]"*
* Setting in `LauncherSettings`: `telemetry_enabled: bool` (default `true`).
* If toggled off in Settings, the telemetry module completely halts all heartbeat timers and drops all outgoing error reporting.

### 5.2 Strict Zero-PII Scrubber (`zircon-launcher`)
Before any telemetry or crash payload leaves the client, it passes through `crates/zircon-launcher/src/telemetry/scrubber.rs`:
```rust
use regex::Regex;
use std::sync::OnceLock;

static PATH_USER_REGEX: OnceLock<Regex> = OnceLock::new();
static RCON_PASS_REGEX: OnceLock<Regex> = OnceLock::new();
static TOKEN_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn scrub_payload(input: &str) -> String {
    let user_re = PATH_USER_REGEX.get_or_init(|| {
        Regex::new(r"(?i)(?:Users[/\\]|home[/\\])([^/\\\s]+)").unwrap()
    });
    let pass_re = RCON_PASS_REGEX.get_or_init(|| {
        Regex::new(r"(?i)(rcon\.password\s*=\s*)([^\r\n]+)").unwrap()
    });
    let token_re = TOKEN_REGEX.get_or_init(|| {
        Regex::new(r"(?i)(bearer\s+|jwt\s+|token\s*=\s*)([A-Za-z0-9\-_]{20,})").unwrap()
    });

    let step1 = user_re.replace_all(input, "Users/<redacted>");
    let step2 = pass_re.replace_all(&step1, "${1}******");
    token_re.replace_all(&step2, "${1}[REDACTED_TOKEN]").into_owned()
}
```

### 5.3 Cloudflare Edge Infrastructure (`cloudflare-telemetry/`)

The telemetry pipeline runs entirely on serverless Cloudflare Workers, persisting metrics in D1 (SQLite) and full crash dumps in R2 Object Storage.

#### 5.3.1 D1 SQLite Schema (`schema.sql`)
```sql
CREATE TABLE IF NOT EXISTS daily_installs (
    install_id TEXT PRIMARY KEY,
    version TEXT NOT NULL,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    last_ping_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS crash_events (
    id TEXT PRIMARY KEY,
    install_id TEXT NOT NULL,
    mc_version TEXT NOT NULL,
    loader TEXT NOT NULL,
    error_signature TEXT NOT NULL,
    r2_object_key TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_installs_last_ping ON daily_installs(last_ping_at);
CREATE INDEX IF NOT EXISTS idx_crashes_signature ON crash_events(error_signature);
```

#### 5.3.2 Cloudflare Worker (`cloudflare-telemetry/src/index.ts`)
```typescript
export interface Env {
  DB: D1Database;
  CRASH_BUCKET: R2Bucket;
  API_SECRET: string;
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);

    if (request.method === "OPTIONS") {
      return new Response(null, {
        headers: {
          "Access-Control-Allow-Origin": "*",
          "Access-Control-Allow-Methods": "POST, OPTIONS",
          "Access-Control-Allow-Headers": "Content-Type",
        },
      });
    }

    // 1. Heartbeat Ping Endpoint
    if (url.pathname === "/v1/telemetry/heartbeat" && request.method === "POST") {
      try {
        const body: any = await request.json();
        const { installId, version, os, arch } = body;

        if (!installId || !version) {
          return new Response("Missing required fields", { status: 400 });
        }

        const now = Math.floor(Date.now() / 1000);
        await env.DB.prepare(
          `INSERT INTO daily_installs (install_id, version, os, arch, last_ping_at, created_at)
           VALUES (?, ?, ?, ?, ?, ?)
           ON CONFLICT (install_id) DO UPDATE SET
             version = excluded.version,
             os = excluded.os,
             arch = excluded.arch,
             last_ping_at = excluded.last_ping_at`
        ).bind(installId, version, os || "unknown", arch || "unknown", now, now).run();

        return new Response(JSON.stringify({ status: "ok" }), {
          headers: { "Content-Type": "application/json" },
        });
      } catch (err: any) {
        return new Response(err.message, { status: 500 });
      }
    }

    // 2. Crash Ingestion Endpoint
    if (url.pathname === "/v1/telemetry/crash" && request.method === "POST") {
      try {
        const payload: any = await request.json();
        const { installId, mcVersion, loader, errorSignature, fullReport } = payload;

        if (!installId || !errorSignature) {
          return new Response("Invalid crash payload", { status: 400 });
        }

        const crashId = crypto.randomUUID();
        const datePrefix = new Date().toISOString().slice(0, 7); // "2026-12"
        const r2Key = `crashes/${datePrefix}/${crashId}.json`;

        // Store full sanitized report in R2
        await env.CRASH_BUCKET.put(r2Key, JSON.stringify(payload), {
          httpMetadata: { contentType: "application/json" },
        });

        // Index in D1
        const now = Math.floor(Date.now() / 1000);
        await env.DB.prepare(
          `INSERT INTO crash_events (id, install_id, mc_version, loader, error_signature, r2_object_key, created_at)
           VALUES (?, ?, ?, ?, ?, ?, ?)`
        ).bind(crashId, installId, mcVersion || "unknown", loader || "unknown", errorSignature, r2Key, now).run();

        return new Response(JSON.stringify({ status: "recorded", crashId }), {
          headers: { "Content-Type": "application/json" },
        });
      } catch (err: any) {
        return new Response(err.message, { status: 500 });
      }
    }

    return new Response("Not Found", { status: 404 });
  },
};
```

#### 5.3.3 `wrangler.toml` Configuration
```toml
name = "zircon-telemetry"
main = "src/index.ts"
compatibility_date = "2026-11-01"

routes = [
  { pattern = "telemetry.zirconmc.net/*", zone_name = "zirconmc.net" }
]

[[d1_databases]]
binding = "DB"
database_name = "zircon-telemetry-d1"
database_id = "your-d1-uuid-here"

[[r2_buckets]]
binding = "CRASH_BUCKET"
bucket_name = "zircon-crash-dumps"
```

---

## 6. Pillar 5: In-App Rich Mod Discovery & Zirky Thematic Modpack Architect

### 6.1 The "Zero-Tab" Principle & Performance-First Architecture
Browsing mods on external websites like CurseForge or Modrinth is plagued by aggressive video advertisements, tracking cookies, and cluttered layouts. Players frequently bounce between 15 open browser tabs trying to read documentation, inspect screenshot galleries, and verify version compatibility.

Zircon introduces an integrated, in-app rich inspection interface built on three core performance principles:
1. **Unimpacted Fast Search ($< 50\text{ ms}$)**: Initial mod search queries (`search_mods`) continue to return lightweight DTOs (title, summary, icon, author, downloads). No heavy markdown bodies or high-resolution screenshot arrays are loaded during search.
2. **On-Demand Lazy Loading with Visual Feedback**: When a user clicks **[▾ Details]** or expands a mod card, the launcher initiates an asynchronous request (`get_mod_rich_details`). While the payload travels, a sleek glassmorphic skeleton/spinner is displayed.
3. **In-Memory LRU Caching**: Once fetched, project screenshots and markdown bodies are cached in memory. Collapsing and re-expanding a card is instantaneous ($0\text{ ms}$).

```
┌────────────────────────────────────────────────────────────────────────┐
│                          FAST SEARCH RESULT                            │
│  [Icon] [Title: "Ice and Fire: Dragons"] [v1.20.1] [Install] [▾ Details]│
└───────────────────────────────────┬────────────────────────────────────┘
                                    │ User clicks [▾ Details]
                                    ▼
┌────────────────────────────────────────────────────────────────────────┐
│                    LAZY-FETCH (Cached in Memory)                       │
│  • Modrinth API: GET /project/{id} (gallery array + body markdown)    │
│  • CurseForge API: GET /v1/mods/{id}/description + screenshots         │
├────────────────────────────────────────────────────────────────────────┤
│                    EXPANDED ACCORDION / DRAWER                         │
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │ SCREENSHOT CAROUSEL: [◀] [Image 1] [Image 2] [Image 3] [▶]        │  │
│  ├──────────────────────────────────────────────────────────────────┤  │
│  │ SANITIZED MARKDOWN DOCUMENTATION:                                │  │
│  │ "Ice and Fire introduces mythological dragons, gorgons, and      │  │
│  │ expansive subterranean dungeons to your survival world..."       │  │
│  ├──────────────────────────────────────────────────────────────────┤  │
│  │ DECLARED DEPENDENCIES:                                           │  │
│  │ • Citadel (Required) • Fabric API (Required)                     │  │
│  └──────────────────────────────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────────────────────┘
```

### 6.2 Rust API Extensions (`zircon-core` & `zircon-launcher`)

#### 6.2.1 Modrinth Rich DTOs (`crates/zircon-core/src/api/modrinth.rs`)
```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase", deserialize = "snake_case"))]
pub struct ModrinthGalleryImage {
    pub url: String,
    #[serde(default)]
    pub featured: bool,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase", deserialize = "snake_case"))]
pub struct ModrinthProjectRich {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub body: Option<String>, // Full markdown documentation
    pub icon_url: String,
    pub author: String,
    pub downloads: u64,
    pub gallery: Vec<ModrinthGalleryImage>,
    pub categories: Vec<String>,
    pub source_url: Option<String>,
    pub wiki_url: Option<String>,
    pub issues_url: Option<String>,
}
```

#### 6.2.2 CurseForge Rich DTOs (`crates/zircon-core/src/api/curseforge.rs`)
```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeScreenshot {
    pub id: i64,
    pub mod_id: i64,
    pub title: String,
    pub description: String,
    pub thumbnail_url: String,
    pub url: String,
}

impl CurseForgeApiClient {
    /// Fetches the raw HTML description of a CurseForge mod.
    pub async fn get_mod_description(&self, mod_id: i64) -> Result<String, ApiError> {
        let url = format!("{BASE_URL}/mods/{mod_id}/description");
        let text = self.get(&url).await?;
        let root: serde_json::Value = serde_json::from_str(&text)?;
        let html = root.get("data").and_then(|d| d.as_str()).unwrap_or("").to_string();
        Ok(html)
    }
}
```

#### 6.2.3 Unified Tauri Command (`crates/zircon-launcher/src/api/mods.rs`)
```rust
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModRichDetails {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub body_markdown: String,
    pub screenshots: Vec<String>,
    pub dependencies: Vec<String>,
    pub categories: Vec<String>,
}

#[tauri::command]
pub async fn get_mod_rich_details(
    provider: String,
    project_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<ModRichDetails, String> {
    // 1. Check in-memory LRU cache
    if let Some(cached) = state.mod_cache.get(&format!("{provider}:{project_id}")).await {
        return Ok(cached);
    }

    // 2. Fetch from appropriate provider API
    let details = match provider.as_str() {
        "modrinth" => {
            let client = &state.modrinth_client;
            let project = client.get_project_rich(&project_id).await.map_err(|e| e.to_string())?;
            ModRichDetails {
                id: project.id,
                title: project.title,
                summary: project.description,
                body_markdown: project.body.unwrap_or_default(),
                screenshots: project.gallery.into_iter().map(|g| g.url).collect(),
                dependencies: vec![],
                categories: project.categories,
            }
        }
        "curseforge" => {
            let client = &state.curseforge_client;
            let mod_id: i64 = project_id.parse().map_err(|_| "Invalid CurseForge mod ID")?;
            let mod_meta = client.get_mod(mod_id).await.map_err(|e| e.to_string())?;
            let html_desc = client.get_mod_description(mod_id).await.unwrap_or_default();
            ModRichDetails {
                id: mod_meta.id.to_string(),
                title: mod_meta.name,
                summary: mod_meta.summary,
                body_markdown: html_desc, // HTML parsed cleanly by frontend
                screenshots: vec![],
                dependencies: vec![],
                categories: mod_meta.categories.into_iter().map(|c| c.name).collect(),
            }
        }
        _ => return Err("Unsupported provider".to_string()),
    };

    // 3. Store in LRU cache
    state.mod_cache.insert(format!("{provider}:{project_id}"), details.clone()).await;
    Ok(details)
}
```

### 6.3 Zirky Thematic Modpack Architect (MCP Integration)

Beyond manual browsing, Zirky is empowered with catalog awareness, allowing users to build complex modpacks via natural language prompts.

#### 6.3.1 New MCP Tool Definitions (`crates/zircon-server/src/ai/mcp.rs`)

| MCP Tool Name | Parameters | Purpose |
| :--- | :--- | :--- |
| `search_mod_catalog` | `query: string, mc_version: string, loader: string, category?: string` | Searches Modrinth/CurseForge for relevant mods matching thematic criteria (e.g., `dragons`, `dungeons`, `economy`). |
| `get_mod_rich_details` | `provider: string, project_id: string` | Retrieves full mod descriptions, declared dependencies, and incompatibility tags. |
| `validate_mod_set` | `mod_ids: string[], loader: string, mc_version: string` | Verifies that all proposed mods share a common loader and auto-resolves missing foundation libraries (e.g. *Fabric API*, *Cloth Config*, *Citadel*). |

#### 6.3.2 Conversational Flow & UI Card Generation
1. **User Prompt**: *"Make me a fantasy server with dragons, deep dungeons to explore, and an economy system for Minecraft 1.20.1 Fabric."*
2. **Zirky MCP Loop (DeepSeek-V4-Flash)**:
   - Tool Call: `search_mod_catalog("dragons", "1.20.1", "fabric")` $\rightarrow$ Resolves *Dragon Mounts: Legacy*.
   - Tool Call: `search_mod_catalog("dungeons", "1.20.1", "fabric")` $\rightarrow$ Resolves *When Dungeons Arise*.
   - Tool Call: `search_mod_catalog("economy trading", "1.20.1", "fabric")` $\rightarrow$ Resolves *Lightman's Currency*.
   - Tool Call: `validate_mod_set(["dragon-mounts", "when-dungeons-arise", "lightmans-currency"], "fabric", "1.20.1")` $\rightarrow$ Auto-appends *Fabric API* and *Resourceful Lib*.
3. **Interactive UI Card**:
   Zirky returns an actionable recommendation block rendered in `ZirkyModpackRecommendationCard.vue`:
   - Summary: **Fantasy RPG & Economy World (5 Mods)**
   - Mod badges with icons, brief explanations of why each mod fits the theme, and version tags.
   - Action Button: **[Install All & Create Server]** (spins up the instance immediately).

---

## 7. Pillar 6: Single-Port Path-Based Multiplexer (`mc.example.com/survival`) & Shareable Invite Links

### 7.1 Why Rethink the Current Port-Based Multiplexer?
Right now, `TcpMultiplexer` (`crates/zircon-server/src/multiplexer/tcp/mod.rs`) binds one global listener on `public_port` (`25565`) **plus** a dedicated `external_mc_port` listener (`25566`, `25567`, `25568`, ...) for each created instance. This creates unnecessary friction for both admins and players:
* **Firewall & Router Headaches**: Admins have to open/forward new port ranges every time they create a new world.
* **Ugly, Hard-to-Remember Addresses**: Telling friends *"Join `mc.example.com:25568`"* feels technical and breaks behind standard HTTPS reverse proxies (`443`) unless messy numeric paths (`/25568`) are tacked on.
* **UI Clutter**: Showing `externalPort` / `public_port` numbers across server cards and launch screens confuses players.

**The New Model**:
* **One Port Open Forever**: Server admins only ever need port **`25565`** open (plus optional `443` via Caddy/Cloudflare Tunnel for TLS).
* **Path-First Addressing**: Every server instance gets a clean, URL-safe **slug** (e.g., `survival`, `creative`, `skyblock`). Players access and share servers as:
  * **`mc.example.com/survival`** (or `https://mc.example.com/survival`)
  * Deep link: **`zircon://join/mc.example.com/survival`**
* **Near-Infinite Servers on One Host**: Spin up 50+ isolated Minecraft instances under `mc.example.com/<slug>` without touching router port-forwarding rules or exposing internal loopback ports in the UI.

### 7.2 How Path Routing Works Over Both HTTP and Minecraft TCP

A critical protocol constraint: standard Minecraft's TCP `0x00` Handshake packet carries a `hostname` string and a `u16` port, **not** a URL path (so DNS/sockets alone cannot connect directly to `mc.example.com/survival` without stripping `/survival`). Zircon solves this cleanly across all layers without requiring wildcard DNS (`*.mc.example.com`):

```
Player pastes "mc.example.com/survival" in Zircon Launcher (or clicks Share Link)
        │
        ├──► 1. HTTP(S) Discovery & Sync (Port 443 or 25565)
        │       GET  https://mc.example.com/survival/status
        │       GET  https://mc.example.com/survival/bom
        │       POST https://mc.example.com/survival/api/wakeup
        │       POST https://mc.example.com/survival/api/join-intent
        │            └─► JoinTicketManager binds (username, peer_ip) -> instance("survival")
        │
        └──► 2. Minecraft Game Traffic (Single Public Port 25565)
                Option A (Primary - Local Handshake-Tagging Relay in zircon-launcher):
                  • Launcher opens 127.0.0.1:<ephemeral> for the game session
                  • Game connects to 127.0.0.1:<ephemeral>
                  • Relay connects to mc.example.com:25565 and appends `\0ZIRCON:survival`
                    to the 0x00 Handshake hostname field
                  • Server TcpMultiplexer parses `\0ZIRCON:survival`, strips the tag,
                    and proxies straight to survival's internal loopback port!
                Option B (Fallback - Ticket-Bound & Subdomain Routing):
                  • Even without the relay, TcpMultiplexer matches the JoinTicket's
                    bound `instance_id` on LoginStart, OR matches `survival.mc.example.com`
                    if wildcard DNS is configured for vanilla clients.
```

### 7.3 Required Architectural Changes

#### 7.3.1 Instance Slug Model (`crates/zircon-core/src/model/instance.rs`)
* Add `pub slug: String` to `InstanceConfig` (with `#[serde(default)]`, auto-generated and kept unique via `normalize_slug(&name)`, e.g. `"Survival SMP"` $\rightarrow$ `"survival-smp"`).
* Keep `external_mc_port` strictly optional / deprecated for legacy vanilla-port compatibility (`0` by default for new path-routed instances, so `TcpMultiplexer::bind_instance` does not spawn extra port listeners unless an admin explicitly opts into a legacy port).
* Update `resolved_connection_address(&self, base_host: &str)` to emit path-style addresses:
  `format!("{base_host}/{}", self.slug)` instead of `{base_host}:{external_mc_port}`.

#### 7.3.2 Path-Based HTTP Routing & Public Share Page (`crates/zircon-server/src/web/`)
* Refactor the `/:port/...` routes in `crates/zircon-server/src/web/app.rs` into clean slug-first `/:slug/...` routes (while keeping numeric port parsing in `resolve_instance_for_ref_from_managers` purely for backwards compatibility):
  * `GET /:slug` $\rightarrow$ **Public Server Invite Landing Page** (renders server icon, banner, MOTD, live player count, mod count, a prominent **"Join in Zircon"** button linking to `zircon://join/<host>/<slug>`, and a **"Download Zircon"** CTA).
  * `GET /:slug/status`, `GET /:slug/bom`, `POST /:slug/api/wakeup`, `POST /:slug/api/join-intent`, `GET /:slug/files/*`
* Update `resolve_instance_for_ref_from_managers` (`crates/zircon-server/src/web/config_routes.rs`) precedence order:
  1. Exact `slug` match (`instances.find_by_slug(clean)`).
  2. Exact `id` match (`instances.get_instance(clean)`).
  3. Hostname/subdomain match (`instances.find_by_hostname(clean)`).
  4. Legacy numeric port fallback (only if `clean` is numeric).

#### 7.3.3 Single-Port TCP Multiplexer & `\0ZIRCON:<slug>` Handshake Tag (`crates/zircon-server/src/multiplexer/` & `tickets.rs`)
1. **`detector.rs`**:
   * Extend `Handshake` with `pub zircon_slug: Option<String>`.
   * When parsing the `0x00` Handshake `server_address` string (which uses `\0`-delimited metadata segments like `\0FML2\0` or BungeeCord forwarding):
     * Extract any segment matching `ZIRCON:<slug>` into `handshake.zircon_slug`.
     * Strip ONLY the `\0ZIRCON:<slug>` segment when forwarding the buffered handshake packet to the backend Minecraft server so vanilla/Fabric/Forge/NeoForge never sees an unexpected suffix.
2. **`handshake.rs`**:
   * Update `resolve_target_instance` precedence:
     1. `handshake.zircon_slug` (exact slug match on `TcpMultiplexer` — handles status pings, waking, login, and reconnects!).
     2. `JoinTicketManager` bound instance for `(username, peer_ip)`.
     3. `find_by_hostname(&handshake.hostname)` (supports `survival.mc.example.com` if wildcard DNS is used).
     4. Active / default instance fallback (for bare `mc.example.com`).
3. **`tickets.rs`**:
   * Add `pub instance_id: Option<String>` to `TicketEntry` so `POST /:slug/api/join-intent` binds the one-time ticket directly to that specific instance.

#### 7.3.4 Launcher Address Parsing, Isolation & Relay (`crates/zircon-launcher/`)
1. **Address Parsing (`crates/zircon-launcher/src/servers.rs`)**:
   * Upgrade `parse_server_address(input: &str)` to preserve non-numeric path slugs:
     ```rust
     pub struct ParsedServerAddress {
         pub host: String,
         pub port: u16,              // Defaults to 25565 (or explicit :port if specified)
         pub slug: Option<String>,   // e.g. Some("survival") for "mc.example.com/survival"
     }
     ```
   * Handle `mc.example.com/survival`, `https://mc.example.com/survival`, and `zircon://join/mc.example.com/survival` uniformly.
   * Update `instance_game_dir(host, port, slug)` to include the slug (`{safe_host}_{slug}` when `slug.is_some()`), ensuring `mc.example.com/survival` and `mc.example.com/creative` never collide on disk.
2. **Local Handshake-Tagging Relay (`crates/zircon-launcher/src/launch/relay.rs`)**:
   * When `slug.is_some()`, spawn a lightweight Tokio TCP relay on `127.0.0.1:0` (ephemeral port) tied to the running game's lifetime.
   * Pass `127.0.0.1:<ephemeral_port>` to `MinecraftRunner` (`--quickPlayMultiplayer` and `servers.dat`), and automatically rewrite the outbound `0x00` Handshake packet to inject `\0ZIRCON:<slug>` while connecting upstream to `<host>:25565`.
   * Zero port-forwarding, zero wildcard DNS, and `< 0.1 ms` loopback overhead.

#### 7.3.5 "Share Link with Friends" Button & Deep-Link UX
* **Zircon Server Admin UI (`crates/zircon-server/assets/web/`)**:
  * Remove raw internal/external port badges from primary server cards; display the clean shareable path (`mc.example.com/survival`) instead.
  * Add a prominent **[Share Link]** button that copies `https://<host>/<slug>` (or `<host>/<slug>`) to the clipboard and opens a share popover (with optional QR code / invite preview).
* **Zircon Launcher (`crates/zircon-launcher/ui/src/views/ServersView.vue` & `JoinByCodeModal.vue`)**:
  * Display `mc.example.com/survival` cleanly on server cards (hiding `:25565` and internal ports from players).
  * Add a **[Share Link]** button right on each server card so any player can invite friends in one click.
  * Upgrade the **Add Server / Join by Link** input so pasting `mc.example.com/survival`, `https://mc.example.com/survival`, or `zircon://join/mc.example.com/survival` immediately previews the server banner/status and adds it.
  * Register the `zircon://` URI scheme via `tauri-plugin-deep-link` so clicking **"Join in Zircon"** on the server's web landing page launches Zircon straight into the join flow.

---

## 8. Step-by-Step Implementation Roadmap

> **Handoff Status & Guardrails for Next Agent (`crates/zircon-server` Vue 3 + Vite Port)**:
> * **Completed**: `shared/ui/` (`@zircon/ui`) + `/playground` and the `crates/zircon-launcher/ui` visual overhaul are complete and building cleanly (`npm run build` in `crates/zircon-launcher/ui`).
> * **Start Here**: Build `crates/zircon-server/ui/` (Vue 3 + Vite + TypeScript + Tailwind consuming `@zircon/ui` & `shared/design-system/`), mirror the launcher's dark Cyber-Obsidian glass tokens/styles in `crates/zircon-launcher/ui/src/style.css` (dark-only, `'cyber-orbs'` default, zero `border-dashed`, `0.55` recessed track `.z-input`/`.z-select`, `0.97` `.z-popover-glass`, `0.92` `.z-modal-dialog` via `<Teleport to="body">`, theme-dynamic `--color-accent`, single-root view components with pure-`transform` choreography), replace `crates/zircon-server/assets/web/` + the hardcoded `include_str!` static routes in `crates/zircon-server/src/web/app.rs` with `rust-embed` (or `include_dir`) serving `ui/dist/` under strict CSP (`script-src 'self'`), and update `.github/workflows/build.yml`.
> * **Audit Legacy Behavior First**: Read `crates/zircon-server/src/web/app.rs` and `crates/zircon-server/assets/web/js/*` + `app.js` to preserve all existing Auth, Instances, Console WebSocket, Mods/Shaders/Packs, Files/Editor, Players, Backups, World, and Settings endpoints cleanly.

### Phase 1: Unified Vue 3 + Vite Server UI, Shared `@zircon/ui` (Dexter Port), Mobile Layout & Visual Cohesion
- [x] Upgrade `shared/design-system/` into TypeScript-checked `shared/ui/` (`@zircon/ui` with `vue-tsc --noEmit`), porting specular glass tokens + `.tabular-nums` (`Dexter_Controller_Project/app/src/assets/theme.css`), contrast/HSL `useTheme` math (`.../composables/useTheme.ts`), `ZSlider.vue` (`.../components/GlassSlider.vue`), `ZAmbientCanvas.vue` (`.../components/AmbientBackground.vue` merged with `ZirconBackground.vue`), and spatial transitions `ZPaneTransition.vue` / `ZStageTransition.vue` (`.../App.vue`).
- [x] Implement canonical `@zircon/ui` primitives (`ZButton`, `ZCard`, `ZWell`, `ZBadge`, `ZInput`, `ZSelect`, `ZModal`, `ZDrawer`, `ZAmbientCanvas`, `ZPaneTransition`, `ZStageTransition`, `ZSlider`) and validate states, contrast safety, background engines, spatial card slides, and a `390px` mobile frame inside dev-only `/playground`.
- [x] Polish `zircon-launcher/ui` visual surfaces & transitions (`ServersView.vue` 2-zone Saved & simplified Discovery cards + hero greeting, `OfflineView.vue` / `InstanceCard.vue` cohesive 2-zone cards, `SkinsView.vue` persistent flicker-free 3D stage + 2-zone skin/cape cards, `LaunchOverlay.vue` & `Game2048.vue`, `ServerConfigModal.vue` teleported obsidian glass, `MissionControlView.vue` frosted standby pill, `.z-segmented-track` inputs, and pure-`transform` right-corner page transitions).
- [x] Scaffold `crates/zircon-server/ui/` (Vue 3 + Vite + TypeScript + Tailwind) consuming `@zircon/ui`, and replace the legacy hardcoded static routes in `crates/zircon-server/src/web/app.rs` (`crates/zircon-server/assets/web/`) with `rust-embed` (or `include_dir`) serving `ui/dist/` under strict CSP (`script-src 'self'`).
- [x] Rebuild `zircon-server/ui` views (`Login`, `Sidebar + Mobile Drawer`, `System Stats`, `Console`, `Mods/Shaders`, `Files` $\rightarrow$ Editor slide, `Players`, `Backups`, `World`, `Settings`) with `@zircon/ui`, mobile card lists, bottom-sheet modals, spatial drill-downs, and the dark-only Cyber-Obsidian glass conventions from `crates/zircon-launcher/ui/src/style.css`.
- [x] Update `.github/workflows/build.yml` (and local build scripts) to run `npm ci && npm run build` inside `crates/zircon-server/ui/` before `cargo build --release -p zircon-server`.
- [x] Execute the **Visual Polish & Data-Fix Sweep** across `crates/zircon-server/ui/`:
  - Unify accent colors to `--color-accent` tokens on `Mods` controls/pills (no clashing native green pills or hardcoded `cyan-*` / `border-dashed`).
  - Fix `Invalid Date`, `0 B` folder sizes, `.jar` file icons, false `INCOMPATIBLE` mod badges, and `0 B / 0 B` telemetry cards.
  - Align `<select>` controls (`<option>` dark surfaces), flatten 3–4x nested boxes, and remove raw port badges where slug links apply.

### Phase 2: Watchdog Circuit Breaker (`crates/zircon-server`)
- [x] Create `crates/zircon-server/src/process/watchdog.rs` with `WatchdogCircuitBreaker`.
- [x] Connect crash window detection, stale `session.lock` cleanup, and OOM checking into `MinecraftProcessManager` in `crates/zircon-server/src/process/manager.rs`.
- [x] Update process exit handler to broadcast `server:crashed` WebSocket event upon circuit trip.
- [x] Add unit tests verifying exponential backoff and circuit breaker tripping after 3 simulated crashes.

### Phase 3: Single-Port Path-Based Multiplexer & Share Links (`zircon-core`, `zircon-server`, `zircon-launcher`)
- [x] Add `slug` to `InstanceConfig` in `crates/zircon-core/src/model/instance.rs` with auto-generation, uniqueness enforcement, and deprecation of mandatory `external_mc_port` allocation.
- [x] Upgrade `detector.rs` and `handshake.rs` in `crates/zircon-server/src/multiplexer/` to parse and strip `\0ZIRCON:<slug>`, and bind `instance_id` on `JoinTicketManager` in `tickets.rs`.
- [x] Update `crates/zircon-server/src/web/app.rs` & `config_routes.rs` with `/:slug/...` routing and the mobile-responsive `GET /:slug` public Share/Invite Web Landing Page.
- [x] Upgrade `parse_server_address` and `instance_game_dir` in `crates/zircon-launcher/src/servers.rs` to retain path slugs and isolate game directories per slug.
- [x] Implement the local handshake-tagging loopback relay in `crates/zircon-launcher/src/launch/relay.rs` and wire it into `commands/launch.rs`.
- [x] Add **[Share Link]** buttons in `ServersView.vue` and the new Vue Server UI, plus `zircon://join/<host>/<slug>` deep-link handling.

### Phase 4: Cloudflare Telemetry Ingestion & Client Scrubber
- [ ] Create `cloudflare-telemetry/` directory with `wrangler.toml`, `package.json`, and `src/index.ts`.
- [ ] Deploy D1 database and R2 bucket on Cloudflare.
- [ ] Create `crates/zircon-launcher/src/telemetry/scrubber.rs` and verify path and secret sanitization with unit tests.
- [ ] Add `crates/zircon-launcher/src/telemetry/mod.rs` to run a 24-hour interval heartbeat ping and transmit sanitized crash reports to `telemetry.zirconmc.net`.
- [ ] Add `telemetry_enabled: bool` to `LauncherSettings` in `crates/zircon-launcher/src/settings.rs` and expose toggle in `SettingsView.vue`.

### Phase 5: In-Daemon MCP Tool Server & SRE Diagnostics
- [x] Implement `crates/zircon-server/src/ai/mcp.rs` exposing 22 SRE, lifecycle, file, player, and catalog tools (including `get_crash_summary`, `list_instance_mods`, `query_modrinth_meta`, `toggle_mod_status`, `patch_config_file`, `verify_server_boot`, `search_mod_catalog`, `validate_mod_set`, `list_instances`, `get_server_status`, `start_server`, `stop_server`, `send_console_command`, `read_console_logs`, `list_files`, `read_file_snippet`, `update_server_properties`, `clear_session_lock`, `rollback_last_change`, `list_players`, `manage_whitelist`, and `manage_ops`).
- [x] Expose an internal JSON-RPC MCP endpoint over the Axum admin API (`/api/mcp`).
- [x] Add unit tests simulating mod disabling and config patching.

### Phase 6: Zirky AI Provider Engine & Modpack Architect Harness
- [x] Implement `crates/zircon-launcher/src/ai/mod.rs` supporting OpenAI, OpenRouter, Anthropic, and local Ollama API schemas (with OAuth PKCE & live `/models` discovery).
- [x] Implement prompt templates for Minecraft crash triage with zero-shot Modrinth dependency resolution.
- [x] Implement prompt templates for natural language thematic modpack curation.
- [x] Support local API key persistence via the launcher's existing settings store.

### Phase 7: In-App Rich Mod Discovery UI & Zirky Remediation Drawer
- [x] Extend `ModrinthApiClient` and `CurseForgeApiClient` in `crates/zircon-core` with gallery, screenshot, and markdown description endpoints.
- [x] Expose `get_mod_rich_details` Tauri command with in-memory LRU caching.
- [x] Implement shared expandable accordion mod card with animated chevron, loading spinner, screenshot carousel, and sanitized markdown renderer.
- [ ] Implement First-Run Telemetry Disclosure Banner in `App.vue` with one-click dismiss and settings shortcut.
- [x] Implement `ZirkyAvatar.vue`, `ZirkyChatWidget.vue`, `ZirkyCrashBanner.vue`, `ZirkyRemediationDrawer.vue`, and `ZirkyModpackRecommendationCard.vue` (with full Zirky opt-out / provider setup links).
- [x] Wire WebSocket event `server:crashed` to launch the Zirky remediation workflow.

### Phase 8: End-to-End Verification
- [ ] Verify the Vue + Vite Server Manager across desktop (1080p/1440p) and mobile (375px–430px) viewports, confirming clean slide-over drawer, card-mode tables, and zero visual drift against the launcher.
- [ ] Verify two servers (`mc.example.com/survival` and `mc.example.com/creative`) run concurrently behind **only port 25565** with isolated client directories, working Share Links, and mobile-friendly browser invite pages.
- [ ] Inject a synthetic Mixin collision into a test Fabric server instance; verify watchdog circuit breaker trips and Zirky diagnoses + fixes it via MCP.
- [ ] Verify that the sanitized crash report and heartbeat ping appear in Cloudflare D1 and R2.
- [ ] Query Zirky with a thematic prompt (e.g. *"fantasy dragons and dungeons"*), verify tool calls to `search_mod_catalog` and `validate_mod_set`, and confirm 1-click installation boots a working server.

---

## 9. Verification Checklist & Success Criteria

1. **Unified Stack, Shared `@zircon/ui`, Mobile Responsiveness & Visual Cohesion**:
   - Both `zircon-launcher` and `zircon-server` run on **Vue 3 + Vite + Tailwind** backed by **Rust (Tauri v2 / Axum)** consuming shared `@zircon/ui` primitives and tokens (validated in the dev-only `/playground`).
   - Server Manager is fully usable on a `390px` mobile viewport (collapsible drawer, touch-friendly tabs, stacked table cards, bottom-sheet modals).
   - Zero glaring visual drift: consistent Cyan accent discipline, no `Invalid Date` / `0 B` / false `INCOMPATIBLE` leaks, no clipped Settings pills, and zero unstyled native dialogs.
2. **Watchdog Resilience**:
   - `session.lock` automatically cleared after abnormal JVM termination.
   - Server reboots with exponential backoff on transient crashes.
   - Fast boot loops halt cleanly after 3 failures within 10 minutes without freezing the UI or locking system ports.
3. **Path-Based Multiplexing & Shareability**:
   - Only port `25565` (and `443` for HTTPS) needs to be open on the host firewall/router for multiple simultaneous servers.
   - `mc.example.com/survival` and `mc.example.com/creative` resolve cleanly in HTTP (`/bom`, `/status`, `/api/join-intent`) and Minecraft TCP without colliding locally.
   - Clicking **"Share Link"** copies a working invite URL with a mobile-friendly browser landing page and `zircon://` deep link.
4. **Zirky SRE & Modpack Architect Precision**:
   - Accurately detects `MixinTransformerError`, `NoSuchMethodError`, and `DuplicateModsException`.
   - Mod toggle actions are strictly isolated to the instance's `mods/` directory.
   - Rollback journal restores the server if a proposed fix fails `verify_server_boot`.
   - Thematic prompt resolves compatible mods with required dependencies auto-included.
5. **In-App Discovery Performance**:
   - Initial mod search renders in $< 50\text{ ms}$ without loading full descriptions.
   - Expanding details displays a loading spinner and caches data in LRU memory for instant re-opening.
   - Screenshot carousel handles network failures gracefully with placeholder icons.
6. **Telemetry & Privacy**:
   - Zero Windows usernames (`C:\Users\<user>`) or credentials in Cloudflare R2 crash files.
   - Disabling telemetry in Settings immediately terminates all network calls to `telemetry.zirconmc.net`.
   - Heartbeat and crash endpoints respond in `< 50\text{ ms}$ globally via Cloudflare Edge.
7. **Open-Core Conversion Funnel**:
   - Self-hosted Zircon Server displays unobtrusive "Deploy to Zircon Cloud" export options with estimated savings vs. legacy hosts.
