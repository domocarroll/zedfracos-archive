# subfracOS Cockpit — Comprehensive Execution Plan

> **Context Package for Delegated Execution**
> Self-contained. No prior conversation assumed. Everything you need is here.
> Date: 2026-04-10 (revised). Author: Dom (founder, Hyprsphere Labs).
> Revision: Addresses Codex critique — adds concept identity model, fresh fork strategy, tighter slices.

---

## TABLE OF CONTENTS

1. [Vision](#vision)
2. [Architecture](#architecture)
3. [Current State Audit](#current-state-audit)
4. [Technical Constraints](#technical-constraints)
5. [Research Findings](#research-findings)
6. [Concept Identity Model](#concept-identity-model)
7. [Execution Plan (9 Phases)](#execution-plan)
8. [Key File Paths](#key-file-paths)
9. [Kernel Rules](#kernel-rules)
10. [Coding Standards](#coding-standards)
11. [IPC Protocol](#ipc-protocol)
12. [Dependency Graph](#dependency-graph)

---

## VISION

subfracOS is a multi-dimensional observatory for collective intelligence. It is NOT an editor with plugins — it is a composed workspace where every instrument shows a different dimensional projection of the same organisational reality.

### The Dimensional Structure

The stack is not layers. It is a **fiber bundle** with the Recursive Semantic Web (RSW) knowledge graph as the base space:

```
4D Hyprsphere (outer manifold — agent entanglement on S3)
     |
3D Game World (Hearth — RuneScape sim + RSW viewer, the lived experience)
     |
2D Paperclip Surface (control plane — tasks, budgets, governance)
     |
  ---+---
     |
  * RSW Knowledge Graph * (the invariant centre — base space of the bundle)
```

**Critical clarification**: Hearth is BOTH the heart (RSW knowledge graph viewer) AND the game world (RuneScape-style simulation with skills, XP, pathfinding, dispatches). They are the same codebase, same binary, two views of the same instrument. Agency HQ (SvelteKit + Phaser) is a web companion only, NOT the primary game world.

### The Three Bodies of the Egregore

Each agent has three bodies unified by slug:
- **World** (Hearth simulation): player entity training skills — the body
- **Graph** (Hearth RSW viewer): orb orbiting documents — the nervous system
- **Matrix** (Element X / matrix_panel): virtual user in rooms — the voice and memory

The Matrix room IS the collective intelligence. "The egregore is the ROOM."

### The One-Click Promise

Click a concept in ANY instrument → ALL other instruments resolve around it:
- Hearth highlights the concept node
- Hyprsphere highlights entangled agents
- Matrix panel filters to relevant threads
- Noo panel filters to agents working on it
- Paperclip panel shows referencing tasks
- Code editor opens the relevant file

---

## ARCHITECTURE

### Composed Workspace (NOT All-in-Zed)

GPUI (Zed's rendering framework) does NOT expose raw GPU access. wgpu renderers cannot run inside GPUI panels. Therefore:

```
Hyprland Desktop (compositor = cockpit frame)
+---------------------------------------------------------------+
|                                                               |
|  +-------------------------+   +---------------------------+  |
|  |                         |   |  subfracOS (Zed fork)     |  |
|  |  Hearth                 |   |                           |  |
|  |  (wgpu Wayland window)  |   |  +---------------------+  |  |
|  |                         |   |  | matrix_panel (GPUI)  |  |  |
|  |  RSW graph + RuneScape  |   |  | rooms, threads       |  |  |
|  |  sim unified in one     |   |  +---------------------+  |  |
|  |  3D renderer            |   |  | noo_panel (GPUI)     |  |  |
|  |                         |   |  | agent lifecycle      |  |  |
|  +-------------------------+   |  +---------------------+  |  |
|  |  Hyprsphere             |   |  | paperclip_panel      |  |  |
|  |  (wgpu Wayland window)  |   |  | (GPUI, REST client)  |  |  |
|  |  600x600, pinned,       |   |  | tasks, budgets       |  |  |
|  |  nofocus overlay        |   |  +---------------------+  |  |
|  +-------------------------+   |  | Code Editor + Danni  |  |  |
|                                 |  +---------------------+  |  |
|                                 +---------------------------+  |
|                                                               |
|       ~/.cache/hearth/selected.json (IPC concept bus)         |
+---------------------------------------------------------------+
```

**3D instruments** = standalone wgpu Wayland windows (Hearth, Hyprsphere)
**Data instruments** = native GPUI panels inside Zed (matrix, noo, paperclip)
**Coordinator** = file-based IPC via ~/.cache/hearth/selected.json
**Compositor** = Hyprland window rules

### IPC Bus

All instruments communicate through `~/.cache/hearth/selected.json`:
- Written by any instrument on concept selection
- Watched by all instruments via inotify/polling
- Source attribution prevents echo loops
- Schema defined in [IPC Schema section](#ipc-schema)

---

## CURRENT STATE AUDIT

### Hearth (~/hearth/) — The Heart + Game World
**Status: 70% — closest to vision**

Built and working:
- 25-crate Rust workspace, 2 binaries (hearth, hearthview)
- 96/97 tests passing (1 layout test fails on 2-node case, harmless)
- wgpu 28.0 3D renderer with 18-pass visual refinement
- Force-directed layout with 8 tuned parameters
- RuneScape-style controls (left-drag=move/pan, right-drag=rotate, scroll=zoom)
- Obsidian vault ingestion (271 nodes, 34 edges)
- 4 node types: Document, Agent, Zone, Concept
- 7 edge types: WikiLink, Backlink, AgentWorking, AgentInZone, Handoff, Prerequisite, Semantic
- Agent orbiting with Hyprsphere motion (elliptical, breathing, drift)
- Simulation engine: tick, entity, 23 RS skills + XP, inventory, A* pathfinding, dispatch (SQLite), orchestrator, skill-map

NOT done:
- **Simulation ↔ graph bridge** (the critical gap — Phase 0)
- Agents are loaded as static nodes; live dispatch status not reflected
- No save/restore of layout positions
- No right-click context menu
- No live NooExecutor wired into dispatch loop

### Hyprsphere (~/hyprsphere/) — 4D Minimap
**Status: 65% standalone, 30% as embeddable**

Built and working:
- Rust/wgpu, 5,419 LOC, Wayland native (Vulkan backend)
- Renders orbs (one per tmux session) with quantum breathing, trails, jitter
- Entanglement lines: 5 types (SameRepo, SharedTools, SharedState, SharedLoad, Proximity)
- 4D rotation across 6 planes, stereographic projection math complete and tested
- Reads tmux state (1.5s polling) + agent hook state (600ms, from ~/.cache/hyprsphere/agents/)
- Hyprland click-to-workspace: click orb → switch workspace
- 600x600, float, centered, pinned, nofocus

Also exists: ~/noosphere/ (fork with GEPA self-evolution, HNSW clustering, headless mode, audio synthesis)

NOT done:
- No concept-click IPC (doesn't read/write selected.json)
- Monolithic binary — not extractable as library crate yet
- No concept-space indexing (orbs map to tmux sessions, not RSW concepts)

### Paperclip (~/paperclip/) — 2D Control Surface
**Status: 80% — most complete piece**

Built and working:
- Node.js/Express 5 + React 19 + PostgreSQL (PGlite for local dev)
- Full working UI at localhost:3100
- Multi-company model (Hyprsphere Labs + Subfractal configured)
- Org charts with reporting trees
- Task management: hierarchical issues, checkout/status lifecycle
- Budget tracking: per-agent monthly caps, cost event ingestion
- Heartbeat scheduling: 30s poll cycle, agent invocations, run tracking
- Board governance: approval gates for agent hiring
- Activity audit log
- 6 agent adapters: Claude Code, Codex, Cursor, OpenCode, Pi, OpenClaw
- REST API: /api/companies, /api/agents, /api/issues, /api/approvals, /api/costs
- CLI: `paperclipai` with setup/config/context/client commands

NOT done:
- No Zed panel (React SPA only)
- No concept-space indexing (tasks don't reference RSW concepts)
- CEO self-hiring not yet implemented

### Noo (~/noo/) — Agent Lifecycle Substrate
**Status: 40% — foundation only**

Built and working:
- 8-crate Rust workspace, compiles clean
- CLI with 11 commands: create, list, connect, destroy, message, transcript, exec, start, stop, push, pull
- File-based JSON state at ~/.noo/
- Local tmux agent management
- Agent types: claude, codex, opencode

NOT done:
- Phase 0 only (local agents). Docker, SSH, sync not tested
- No heartbeat/governance (Phase 2 — Paperclip patterns)
- No Matrix bridge, no Hyprsphere state feed

### Element X Fork (~/element-x-android/) — Matrix Client
**Status: 5% toward Zed integration**

Built and working:
- Android app fully rebranded: com.hyprsphere.chat
- APK built and tested on Galaxy Z Flip
- matrix-rust-sdk 26.03.0 integrated (as Maven artifact)
- App name, icon, palette, deep links all Hyprsphere-branded

NOT done:
- **Android only.** Zero desktop/web work.
- No matrix_panel crate in subfracOS
- No GPUI integration of any kind
- Aurora (Element X Web via WASM) not explored

### subfracOS (~/subfracOS/) — The Frame
**Status: FRESH FORK REQUIRED**

**Decision (2026-04-10)**: The old fork is 3,666 commits behind upstream Zed (last build Dec 2025). Rather than rebase, we fresh-fork from the latest stable Zed release and port custom crates forward.

**Base version**: Fork from Zed `v0.230.1` (latest stable) or upstream main at `20f7308677` (2026-04-03).

**Custom code to port forward** (~7,633 lines total):
- `brand_vault` (175 LOC) — Obsidian vault parser
- `brand_vault_core` (519 LOC) — core parsing and link graph
- `brand_vault_panel` (479 LOC) — GPUI panel for vault browsing
- `acp_tools` (643 LOC) — ACP stream message inspector
- `acp_thread` (4,136 + 476 + 422 + 551 + 232 = 5,817 LOC) — ACP thread management (5 files)

**Port strategy**: Create fresh fork → add custom crates as workspace members → adapt to any GPUI API changes since the original was written. All custom crates use modern GPUI patterns (Entity<T>, Context<T>, Window) so adaptation should be minimal.

**New panels to build** (on fresh fork): noo_panel, matrix_panel, paperclip_panel

### Continuwuity (Matrix Homeserver)
**Status: Running**
- continuwuity v0.5.7 at matrix.subfrac.cloud
- 112 virtual agent users registered via Application Service
- 14 rooms: 13 department generals + #agency-town-square
- Infrastructure details in separate INFRA.md (not included in delegable context)

---

## TECHNICAL CONSTRAINTS

### GPUI Rendering Limitations
- GPUI uses blade_graphics internally — `pub(crate)`, NOT exposed to panels
- Panels can use: `canvas()` with `window.paint_quad/path/image`, `img()`, text rendering
- **No wgpu access from panels**
- **No webview panels** (zero webview support in Zed)
- CVPixelBuffer surface is macOS-only — not useful on Linux
- Complex 3D rendering MUST stay in standalone Wayland windows

### GPUI Panel Pattern (from brand_vault_panel)
```rust
pub struct MyPanel {
    focus_handle: FocusHandle,
    workspace: WeakEntity<Workspace>,
    width: Option<Pixels>,
    _subscriptions: Vec<Subscription>,
    // ... your state
}

// Implement: Panel, Focusable, Render, EventEmitter<PanelEvent>
// Register in init(cx: &mut App) with workspace.register_action()
// Then call my_panel::init(cx) in zed.rs main init
```

### matrix-rust-sdk Integration Path
- `matrix-sdk 0.16` on crates.io — pure Rust, native Cargo dependency
- No FFI needed — direct workspace member
- Features: e2e-encryption, sqlite, native-tls
- Async via tokio (compatible with Zed's async runtime)
- ~25-30 transitive crates, ~500KB-1MB binary size impact

### Hearth Sim-Graph Bridge Surface
- Slug is the join key: EntityKind::Player.slug == NodeId::agent(slug) == orchestrator.active_dispatch(slug)
- World.tick() returns Vec<WorldEvent> (EntityMoved, ActionChanged, XpGain, LevelUp)
- Single assignment: each entity has exactly ONE action per tick — deterministic
- Layout is stateless: can override positions per frame without breaking force sim
- hearthview already does full GPU sync every frame — just mutate graph before render call
- Type mismatch: EntityId(u32) vs NodeId(String), TilePosition(u16,u16,u8) vs Vec3(f32,f32,f32)

---

## RESEARCH FINDINGS

### GPUI Panel Integration
- File reference: ~/subfracOS/crates/brand_vault_panel/src/brand_vault_panel.rs
- Panel trait: ~/subfracOS/crates/workspace/src/dock.rs
- Canvas element: ~/subfracOS/crates/gpui/src/elements/canvas.rs
- Window paint API: ~/subfracOS/crates/gpui/src/window.rs (paint_quad, paint_path, paint_image)
- Blade renderer (internal GPU): ~/subfracOS/crates/gpui/src/platform/blade/blade_renderer.rs

### Matrix SDK for Desktop
- matrix-sdk 0.16 on crates.io (Dec 2025, ~85k downloads, stable)
- Element X Android uses precompiled AAR via UniFFI; for Zed we use native Rust crate directly
- Core flow: ClientBuilder::new().homeserver_url(url).build() → login → rooms() → timeline → send()
- Session persistence via SQLite (matrix-sdk feature)
- Continuwuity config: ~/cafadre-ge/homeserver/continuwuity.toml (allow_registration = true)

### Hearth Bridge Code Estimate
- New crate: hearth-graph-bridge (~600 lines)
- Integration: ~15 lines in hearthview/main.rs (call bridge.sync_agents() after world.tick())
- Need: graph.node_mut() method on WorldGraph (1 line)
- Event-driven preferred: subscribe to WorldEvent::ActionChanged instead of polling

---

## CONCEPT IDENTITY MODEL

> This is the foundational ontology. Without it, cross-instrument resolution is heuristic string matching, not durable identity joins. This must be defined BEFORE building panels.

### The Canonical ID

The RSW NodeId IS the canonical concept identity across all systems:

```
ConceptId = "prefix:kebab-case-name"

Examples:
  "doc:intention-execution-razor"
  "agent:research-alpha"
  "zone:mining-guild"
  "concept:elephant-carpaccio"
```

The Obsidian vault (RSW) is the **single source of truth**. Every other system references concepts by their RSW NodeId as a foreign key.

### Cross-System Mapping

Each system must maintain a mapping from its native IDs to ConceptIds:

| System | Native ID | Mapping Mechanism | Example |
|--------|-----------|-------------------|---------|
| **Hearth** | `NodeId(String)` | Native — NodeId IS the ConceptId | `NodeId("doc:intention-execution-razor")` |
| **Paperclip** | `issue.id ("HYP-42")` | New field: `concept_refs: ConceptId[]` on issues table | `HYP-42.concept_refs = ["doc:agent-orchestration"]` |
| **Matrix** | Room ID / thread ID | Room topic metadata: `concept:doc:some-concept` | Room topic contains parseable concept tag |
| **Hyprsphere** | Orb index (tmux session) | Agent slug → lookup active dispatch → dispatch references concept | Indirect via noo/dispatch chain |
| **Noo** | Agent slug | Dispatch prompt → skill-map → concept mapping | Indirect via orchestrator routing |
| **Code editor** | File path | Vault path → NodeId mapping (e.g., `web/concepts/foo.md` → `doc:foo`) | Direct for vault files |

### Resolution Protocol

Given a `ConceptId`, each instrument resolves to its local entities:

```
resolve(concept_id: ConceptId) -> InstrumentState
  Hearth:     graph.find_node(concept_id) → highlight + center
  Paperclip:  GET /api/issues?concept_ref={concept_id} → filter task list
  Matrix:     search rooms/threads with topic containing concept_id → filter
  Hyprsphere: find agents whose active dispatch references concept_id → highlight orbs
  Noo:        find agents with dispatches referencing concept_id → filter list
  Editor:     concept_id → vault_path → open file
```

### Implementation Requirements

1. **Paperclip schema change**: Add `concept_refs TEXT[]` column to issues table. Populate via task creation UI or API. This is Phase -1 work.
2. **Matrix room metadata**: Set room topic to include `[concept:doc:some-name]` tags. Parseable by regex, not heuristic name matching.
3. **Dispatch → concept mapping**: Orchestrator already routes dispatches via skill-map. The skill-map entries should reference ConceptIds explicitly.
4. **IPC bus carries ConceptId**: The selected.json event payload uses ConceptId as the primary key, not display names or heuristics.

---

## EXECUTION PLAN

### Phase -1: Concept Identity Model — Define the shared ontology

**R&D Hypothesis**: Can a single concept identity namespace (RSW NodeId) serve as a durable foreign key across 5+ heterogeneous systems (graph DB, task manager, chat, 4D visualizer, agent manager)?

**Codebase**: ~/hearth/ (primary), ~/paperclip/ (schema change)

| Slice | Description |
|-------|-------------|
| -1.1 | Document the ConceptId format and cross-system mapping table (this section of the plan). Write as ~/hearth/docs/CONCEPT-IDENTITY.md for reference by all instruments. |
| -1.2 | Ensure Hearth's NodeId constructor enforces the `prefix:kebab-name` format. Add validation. |
| -1.3 | Add `concept_refs` field to Paperclip's issues schema (Drizzle migration). Update create/update API endpoints to accept concept refs. |
| -1.4 | Update Matrix room topics for the 14 existing rooms to include `[concept:department-name]` tags. Script via continuwuity admin API or Matrix SDK. |
| -1.5 | Update Hearth's dispatch/skill-map to include ConceptId references on each route (which RSW concept does this skill map to?). |

**Validation**: Query each system for a known concept (e.g., "doc:agent-orchestration"). Each system returns its local entities referencing that concept. No heuristic matching — durable ID joins only.

---

### Phase 0: The Heartbeat — Make Hearth's simulation visible in the graph viewer

**R&D Hypothesis**: Can force-directed graph visualization be unified with discrete-event agent simulation such that tile-based entity positions project into the graph without breaking layout convergence?

**Codebase**: ~/hearth/

| Slice | Description | LOC Est |
|-------|-------------|---------|
| 0.1 | Create `crates/hearth-graph-bridge/` crate. Types: `GraphBridge` struct, `sync_agents()` method signature. Add to workspace Cargo.toml. | ~100 |
| 0.2 | Implement agent status sync: iterate `world.players()`, find matching graph node by `NodeId::agent(slug)`, update `NodeKind::Agent.status` from `world.actions.get(entity_id).status()`. Agents change color in renderer based on status. | ~150 |
| 0.3 | Implement dispatch edge sync: check `orchestrator.active_dispatch(slug)` for each agent. When active, add `EdgeKind::AgentWorking` edge from agent node to the concept/document node referenced by the dispatch. Remove edge when dispatch completes. | ~150 |
| 0.4 | Position projection: `TilePosition(x: u16, z: u16)` → `Vec3(x as f32, elevation, z as f32)`. Working agents elevate (y=5.0). Option to freeze agent nodes in force layout vs. let them float freely. | ~100 |
| 0.5 | Event-driven updates: subscribe to `Vec<WorldEvent>` returned by `world.tick()`. React to `ActionChanged` and `EntityMoved` events instead of full scan each frame. | ~100 |
| 0.6 | Wire into hearthview render loop: after `world.tick()` and before render, call `bridge.sync_agents(&mut graph, &mut layout, &world, &orchestrator)`. End-to-end: create dispatch → watch agent walk → graph shows working edge → dispatch completes → edge removed. | ~15 |

**Validation**: Launch hearthview with a loaded Obsidian vault. Create a dispatch via the dispatch CLI/API. See the agent node change color (idle → working), see an AgentWorking edge appear connecting the agent to the relevant concept node, see the agent elevate slightly. When dispatch completes, edge disappears, agent settles back.

**Key files to read first**:
- `~/hearth/bins/hearthview/src/main.rs` — the render loop, node instance building, event handling
- `~/hearth/crates/hearth-world/src/world.rs` — World.tick(), EntityStore, player iteration
- `~/hearth/crates/hearth-orchestrator/src/lib.rs` — dispatch → agent routing, active_dispatches map
- `~/hearth/crates/hearth-dispatch/src/lib.rs` — DispatchStore, Dispatch struct, status enum
- `~/hearth/crates/hearth-graph/src/graph.rs` — WorldGraph, GraphNode, GraphEdge, NodeKind, EdgeKind
- `~/hearth/crates/hearth-entity/src/lib.rs` — Entity, EntityId, EntityKind, TilePosition

---

### Phase 1: The IPC Protocol — Shared concept-space coordination

**R&D Hypothesis**: Can file-based IPC with inotify watching provide sub-100ms latency for cross-instrument concept selection?

**Shared artifact**: `~/.cache/hearth/selected.json`

| Slice | Description |
|-------|-------------|
| 1.1 | Define ConceptSelection JSON schema (see [IPC Schema](#ipc-schema)). Document in ~/subfracOS/.planning/IPC-SCHEMA.md |
| 1.2 | Hearth: extend existing click handler to write full schema (currently writes partial JSON) |
| 1.3 | Hyprsphere: add inotify watcher on selected.json. On change, find entangled agents around the selected concept, highlight them (pulse animation, color shift) |
| 1.4 | Bidirectional: Hyprsphere click → write selected.json with source="hyprsphere" → Hearth reads, highlights concept node |

**Codebase**: ~/hearth/ (1.2), ~/hyprsphere/ or ~/noosphere/ (1.3, 1.4)

**Validation**: Click concept in Hearth → Hyprsphere highlights entangled agents (< 100ms). Click orb in Hyprsphere → Hearth highlights concept node.

---

### Phase 1.5: Fresh Fork — Rebase subfracOS on current Zed

**Not R&D — infrastructure housekeeping.**

**Codebase**: New fork of zed-industries/zed

| Slice | Description |
|-------|-------------|
| 1.5.1 | Fork zed-industries/zed at tag `v0.230.1` to domocarroll/subfracOS (new branch or reset existing). |
| 1.5.2 | Port `brand_vault` + `brand_vault_core` (694 LOC). Add as workspace members. `cargo check`. |
| 1.5.3 | Port `brand_vault_panel` (479 LOC). Adapt to any GPUI API changes. `cargo check`. |
| 1.5.4 | Port `acp_tools` (643 LOC). `cargo check`. |
| 1.5.5 | Port `acp_thread` (5,817 LOC across 5 files). This is the largest piece — may need GPUI API adaptation. `cargo check`. |
| 1.5.6 | Full build: `cargo build --release`. Verify subfracOS launches with all ported panels functional. |

**Validation**: subfracOS builds from current Zed base with all custom crates working. Brand vault panel opens and browses vault. ACP tools inspect streams. Clean foundation for new panels.

---

### Phase 2: Noo Panel — First GPUI panel in subfracOS

**R&D Hypothesis**: Can GPUI's Entity/Panel architecture support real-time agent lifecycle management with sub-second state refresh from filesystem state?

**Codebase**: ~/subfracOS/ (new crate: crates/noo_panel/)

| Slice | Description |
|-------|-------------|
| 2.1 | Scaffold `noo_panel` crate: Cargo.toml (deps: gpui, workspace, ui, theme, settings), Panel trait impl, toggle action, empty panel renders in subfracOS dock. Register in zed.rs init. |
| 2.2 | Agent list: read ~/.noo/agents/*.json files. Parse into agent structs. Render as GPUI List with: name, status badge, department tag. |
| 2.3 | Lifecycle commands: buttons for Create, Connect, Destroy, Message. Each shells out to `noo` CLI via std::process::Command. Success/error feedback in panel. |
| 2.4 | Live refresh: poll ~/.noo/ directory every 1s (or inotify). Panel re-renders when agent state changes. |
| 2.5 | Concept-link: read ~/.cache/hearth/selected.json. Filter agent list to show only agents whose active dispatch references the selected concept. |

**Key reference**: ~/subfracOS/crates/brand_vault_panel/src/brand_vault_panel.rs (the pattern to follow)

**Validation**: Build subfracOS. Open noo panel via keybinding. See agents listed. Click "Create" → agent appears. Switch to Hearth, click concept → noo panel filters.

---

### Phase 3: Matrix Panel — The nervous system in Zed

> **Complexity warning**: This is a subsystem integration, not a simple panel. matrix-sdk brings a long-running sync engine, SQLite persistence, credential management, and async orchestration. Treat this as a multi-sprint effort, not a single phase.

**R&D Hypothesis**: Can matrix-rust-sdk's async sync loop coexist with GPUI's event-driven rendering model without blocking the UI thread?

**Codebase**: ~/subfracOS/ (new crate: crates/matrix_panel/)

**Sub-phase 3A: Prove the SDK compiles in the Zed workspace**

| Slice | Description |
|-------|-------------|
| 3A.1 | Add `matrix-sdk = "0.16"` to a new `matrix_panel` crate. Ensure it compiles alongside the 200+ crate Zed workspace. Resolve any dependency conflicts (tokio versions, openssl/rustls, etc). This slice produces NO UI — just a green `cargo check`. |
| 3A.2 | Scaffold Panel trait impl. Empty panel with "Matrix" title renders in subfracOS dock. Toggle keybinding works. |
| 3A.3 | Background login: spawn a background task that connects to matrix.subfrac.cloud with hardcoded test credentials. Log success/failure. Display connection status text in panel. No UI beyond a status line. |

**Sub-phase 3B: Read-only client**

| Slice | Description |
|-------|-------------|
| 3B.1 | Room list: after login, fetch joined rooms. Render as GPUI List: room name only. Click to select (stores selected room in panel state). |
| 3B.2 | Message timeline: for selected room, load 20 recent messages. Render: sender + text. No timestamps, no formatting, no scroll. Just prove the sync loop delivers data to GPUI. |
| 3B.3 | Live sync: subscribe to room events. When a new message arrives, panel updates via `cx.notify()`. Prove real-time reactivity. |

**Sub-phase 3C: Interactive client**

| Slice | Description |
|-------|-------------|
| 3C.1 | Send message: text input + enter to send. Optimistic UI update. |
| 3C.2 | Session persistence: SQLite store so login survives app restart. Credential storage in Zed settings. |
| 3C.3 | Concept-linked filtering: read selected.json ConceptId. Parse room topics for `[concept:...]` tags. Filter room list to matching rooms. |
| 3C.4 | Dispatch thread rendering: recognize dispatch lifecycle format in message content. Visual indicators for active vs completed dispatches. |

**Validation per sub-phase**:
- 3A: `cargo check` passes with matrix-sdk in workspace. Panel appears in dock.
- 3B: Open panel, see rooms, click room, see messages, see live updates.
- 3C: Send message, restart app (session persists), click concept in Hearth → panel filters.

---

### Phase 4: Paperclip Panel — 2D control surface in Zed

**Codebase**: ~/subfracOS/ (new crate: crates/paperclip_panel/)

| Slice | Description |
|-------|-------------|
| 4.1 | Scaffold `paperclip_panel` crate: HTTP client to localhost:3100 (Paperclip REST API). Panel trait, toggle. |
| 4.2 | Task list: GET /api/companies/:companyId/issues. Render: title, assignee slug, status badge. Click to expand. |
| 4.3 | Task detail: expandable view with description, comments, status transition buttons (todo → in_progress → done). |
| 4.4 | Budget dashboard: GET /api/companies/:companyId/costs. Render: per-agent spend bars, monthly budget cap, utilisation percentage. Use canvas() for bar charts. |
| 4.5 | Approval queue: GET /api/companies/:companyId/approvals. Approve/Reject buttons. POST mutations via API. |
| 4.6 | Concept-linked filtering: match task titles/tags to selected RSW concept from selected.json. |

**Prerequisite**: Paperclip running at localhost:3100. Start with: `cd ~/paperclip && pnpm dev`

**Validation**: Build subfracOS. Open paperclip panel. See tasks. Approve a hire. Check budgets. Click concept in Hearth → panel filters.

---

### Phase 5: Hyprland Cockpit Composition

**Codebase**: Hyprland config + justfile

| Slice | Description |
|-------|-------------|
| 5.1 | Hyprland window rules: `windowrulev2 = float, class:^(hearthview)$` etc. Hearth centered 60% width. Hyprsphere 600x600 pinned nofocus. subfracOS right 40%. |
| 5.2 | Startup justfile: `just cockpit` target. Launches: Paperclip (background), noo agents, hearthview, hyprsphere, subfracOS. Positions via hyprctl dispatch. |
| 5.3 | Focus toggle: Super+F fullscreens any window for deep focus, unfullscreen returns to cockpit layout. |
| 5.4 | Waybar metrics: THROUGHPUT (tokens/min), COMBO (consecutive agents unblocked), IDLE TIME, CAPACITY. Read from agent hook state files. |

**Config locations**: ~/.config/hypr/hyprland.conf, ~/justfile or ~/subfracOS/justfile

**Validation**: Run `just cockpit`. All instruments launch and auto-position. Super+F toggles focus. Waybar shows live metrics.

---

### Phase 6: One Click, All Dimensions — Concept-space unification

**R&D Hypothesis**: Can 5+ heterogeneous instruments resolve around a shared concept within 200ms via file-based IPC?

| Slice | Description |
|-------|-------------|
| 6.1 | Unified selection schema: all instruments read AND write selected.json with source attribution. Echo-loop prevention via source field check. |
| 6.2 | Hearth click → all: concept selection propagates to Hyprsphere (highlights), Matrix (filters), Noo (filters), Paperclip (filters) |
| 6.3 | Hyprsphere click → all: orb click identifies agent → writes agent's active concept → others resolve |
| 6.4 | Matrix click → all: clicking a dispatch thread extracts concept reference → others resolve |
| 6.5 | Paperclip click → all: clicking a task extracts concept tag → others resolve |
| 6.6 | Code editor → all: opening a file matches against RSW document nodes → others resolve |

**Validation**: Start cockpit. Click in ANY instrument. ALL others resolve within 200ms. Full bidirectional concept coordination.

---

### Phase 7: Upstream Decision (Strategic, do anytime)

**Recommendation**: Cherry-pick critical security and AI features from upstream Zed. Do NOT full rebase. Accept subfracOS as a product fork. The 4+ custom panel crates will have deep GPUI integration that upstream changes could break.

- subfracOS is currently 3,666 commits behind upstream
- 7 commits ahead (brand_vault, acp_tools, acp_thread, Danni integration)
- Last build: Dec 2025

---

## KEY FILE PATHS

### Hearth (~/hearth/)
```
bins/hearthview/src/main.rs          — interactive 3D viewer (the hero binary)
bins/hearth/src/main.rs              — CLI with --dispatch loop
crates/hearth-world/src/world.rs     — World.tick(), EntityStore, player iteration
crates/hearth-orchestrator/src/lib.rs — dispatch → agent routing
crates/hearth-dispatch/src/lib.rs    — DispatchStore (SQLite), Dispatch struct
crates/hearth-graph/src/graph.rs     — WorldGraph, GraphNode, GraphEdge, NodeKind, EdgeKind
crates/hearth-graph/src/layout.rs    — ForceLayout, LayoutConfig, LayoutState
crates/hearth-entity/src/lib.rs      — Entity, EntityId, EntityKind, TilePosition
crates/hearth-skill/src/lib.rs       — 23 RuneScape skills + XP curve
crates/hearth-action/src/lib.rs      — Action enum (Idle, WalkTo, TrainSkill)
Cargo.toml                           — workspace with 25 member crates
```

### Hyprsphere (~/hyprsphere/)
```
src/main.rs            — entry point, winit event loop
src/app.rs             — App state, tick loop, agent polling
src/render/mod.rs      — wgpu renderer, orb instances, entanglement lines
src/render/shaders.wgsl — vertex/fragment shaders
src/state/mod.rs       — agent state, tmux polling, hook reading
src/projection.rs      — 4D→3D stereographic, 3D→2D perspective
Cargo.toml             — deps: wgpu 28.0, winit 0.30, glam
```

### subfracOS (~/subfracOS/)
```
Cargo.toml                                          — workspace (200+ crates)
crates/zed/src/main.rs                              — app entry point, init calls
crates/brand_vault_panel/src/brand_vault_panel.rs   — REFERENCE: GPUI panel pattern
crates/acp_tools/src/acp_tools.rs                   — ACP stream inspector
crates/workspace/src/dock.rs                        — Panel trait definition
crates/gpui/src/elements/canvas.rs                  — Canvas paint API
crates/gpui/src/window.rs                           — paint_quad, paint_path, paint_image
dist/subfracos-linux-x64.tar.gz                     — last build (Dec 2025)
```

### Paperclip (~/paperclip/)
```
doc/SPEC.md                        — V1 spec
doc/GOAL.md                        — product goal
server/src/routes/                  — REST API routes
packages/db/src/schema/             — 36 tables (Drizzle)
ui/src/pages/                       — 24 React pages
ui/src/api/                         — API client
```

### Noo (~/noo/)
```
noo-cli/src/main.rs     — CLI entry (11 commands)
noo-core/src/lib.rs     — AgentId, HostId, AgentState enums
noo-state/src/lib.rs    — file-based JSON state (~/.noo/)
noo-tmux/src/lib.rs     — tmux session management
noo-agent/src/lib.rs    — agent lifecycle (create, destroy, start, stop)
.planning/PLAN.md       — full plan with Phase 0-3
```

### IPC
```
~/.cache/hearth/selected.json      — concept selection bus (read/write by all instruments)
~/.cache/hyprsphere/agents/        — agent hook state files (JSON per agent)
~/.cache/hyprsphere/state.json     — hyprsphere output state
~/.noo/agents/                     — noo agent state files
```

### Matrix Infrastructure
```
Homeserver: matrix.subfrac.cloud (continuwuity)
112 virtual users: @agent-{slug}:subfrac.cloud
14 rooms: 13 departments + #agency-town-square
```
Note: VPS access, SSH keys, and auth tokens are in separate INFRA.md (not included in delegable context for security).

---

## KERNEL RULES

All work at Hyprsphere Labs follows these non-negotiable rules from the kernel documents:

### Process (PROCESS.md)
- **Operating loop**: DECOMPOSE → SCAFFOLD → EXECUTE → VALIDATE → SYNTHESISE
- **Elephant Carpaccio**: ultra-thin vertical slices, each end-to-end valuable
- **Commit protocol**: R&D-NNN format with Hypothesis/Method/Result/Learning

### Structure (STRUCTURE.md)
- **Four-layer stack**: Skill → Agent → Command → Just
- **Graduated intervention**: Observe → Alert → Advise → Intervene → Cut
- **Workspace isolation**: each agent workspace has independent context

### Compliance (COMPLIANCE.md)
- **Three eligibility tests per R&D activity**: technical uncertainty, systematic progression, new knowledge purpose
- **Contemporaneous documentation**: document as you go, never retrospectively
- **Git log = R&D journal**: commit messages satisfy compliance by construction

### Composition (COMPOSITION.md)
- **Growth through parser types, not headcount**
- **Reuse before invention**: check existing patterns first
- **Every capability in the web**: document new concepts in RSW

### Evolution (EVOLUTION.md)
- **GEPA cycle**: DEFINE → MEASURE → EVOLVE → SELECT → DEPLOY
- **Assert (must) vs Suggest (should)**: compliance is non-negotiable, best practices are aspirational
- **Pareto frontier**: maintain diverse approaches, don't collapse to single optimum

---

## CODING STANDARDS

### Rust (Hearth, Hyprsphere, Noo, subfracOS)
- **Immutability**: always create new objects, never mutate
- **File size**: 200-400 lines typical, 800 max
- **Functions**: < 50 lines
- **Error handling**: thiserror for library errors, anyhow for binaries
- **No unwrap() outside tests**
- **Types**: NewType IDs (AgentId, NodeId), not bare strings
- **Tests**: minimum 80% coverage, TDD workflow (red → green → refactor)
- **Edition**: 2024 for new crates, match workspace for existing

### GPUI Panels (subfracOS)
- Use modern patterns: Entity<T>, Context<T>, Window (NOT deprecated Model/AppContext)
- Panel trait + Focusable + Render + EventEmitter<PanelEvent>
- Register in init(cx: &mut App) with workspace.register_action()
- Reference implementation: brand_vault_panel

### Git
- Commit format: `R&D-NNN: [slice title]\n\nHypothesis: ...\nMethod: ...\nResult: ...\nLearning: ...`
- Conventional types: feat, fix, refactor, docs, test, chore
- Co-Author-By trailer on all commits
- Never skip hooks, never force push without asking

---

## IPC PROTOCOL

### Design Constraints

The IPC bus must handle:
- **Multiple writers**: any instrument can write at any time
- **Ordering**: receivers must process events in causal order
- **Atomicity**: partial writes must not be visible to readers
- **Stale-writer handling**: old events must not overwrite newer ones

### ConceptSelection Event (written to ~/.cache/hearth/selected.json)

```json
{
  "version": 1,
  "sequence": 47,
  "concept_id": "doc:intention-execution-razor",
  "node_type": "Document",
  "display_name": "Intention-Execution Razor",
  "source_instrument": "hearth",
  "timestamp_ms": 1712649600000,
  "metadata": {
    "vault_path": "web/concepts/intention-execution-razor.md",
    "gravity": 9,
    "layer": "Philosophy"
  }
}
```

**Fields:**
- `version`: schema version (always 1 for now)
- `sequence`: monotonically increasing counter. Writers read current sequence, increment, write. Receivers ignore events with sequence <= their last processed. This handles stale-writer and ordering.
- `concept_id`: ConceptId string from RSW (prefix:kebab-name format). This is the CANONICAL identity — not a display name, not a heuristic match.
- `node_type`: "Document" | "Agent" | "Zone" | "Concept"
- `display_name`: human-readable name (for UI display only, never for matching)
- `source_instrument`: "hearth" | "hyprsphere" | "matrix" | "noo" | "paperclip" | "editor"
- `timestamp_ms`: Unix ms (wall clock, secondary to sequence for ordering)
- `metadata`: optional enrichment (vault path, gravity, layer)

**Atomicity**: writers write to a temp file then `rename()` into place. On Linux, `rename()` is atomic within a filesystem. Readers never see partial content.

**Echo prevention**: each instrument ignores events where `source_instrument` matches self AND events where `sequence` <= last processed sequence.

**File watching**: use `notify` crate (inotify on Linux) for event-driven updates. Fallback: poll every 100ms.

**Future upgrade path**: if file-based IPC becomes a bottleneck (unlikely at current scale of 1 human + 5 instruments), migrate to Unix domain socket with the same JSON schema. The schema is transport-independent.

---

## DEPENDENCY GRAPH

```
Phase -1 (Concept Identity Model — the shared ontology)
    |
    +---> Phase 0 (Heartbeat — Hearth sim-graph bridge, uses ConceptIds)
    |         |
    |         +---> Phase 1 (IPC Protocol — typed ConceptId bus)
    |
    +---> Phase 1.5 (Fresh Fork — rebase subfracOS on current Zed)
              |
              +---> Phase 2 (Noo Panel — learn GPUI pattern)     \
              |                                                    |-- can parallel
              +---> Phase 3A (Matrix — prove SDK compiles)        /
              |         |
              |         +---> Phase 3B (Matrix — read-only client)
              |                   |
              |                   +---> Phase 3C (Matrix — interactive)
              |
              +---> Phase 4 (Paperclip Panel — REST client)
              |
              +---> Phase 5 (Hyprland Cockpit — compose instruments)
                        |
                        +---> Phase 6 (Concept Unification — one click, all dimensions)
```

**Phase -1 is the TRUE critical path.** It defines the ontology that all instruments join against.
**Phase 0 and Phase 1.5 can run in parallel** — one is Hearth work, the other is Zed fork work.
**Phases 2, 3A, 4 can run in parallel** once the fresh fork is building.
**Phase 3 is 3 sub-phases** (SDK compilation, read-only, interactive) — not one horizontal bundle.
**Phase 6 requires all panels** to implement ConceptId-based resolution (not heuristic matching).

---

## EXECUTION NOTES

### Start Phase 0 at ~/hearth/
1. Read the 6 key files listed in Phase 0
2. Create crates/hearth-graph-bridge/Cargo.toml (deps: hearth-graph, hearth-world, hearth-orchestrator, hearth-entity, hearth-dispatch)
3. Add "crates/hearth-graph-bridge" to workspace members in root Cargo.toml
4. Implement slices 0.1 through 0.6 sequentially
5. Test with: `cargo run --bin hearthview -- --vault ~/path/to/obsidian/vault`

### Build subfracOS
```bash
cd ~/subfracOS
# For dev testing (debug build, faster):
cargo run --release
# For full build:
cargo build --release
```
Note: Full build takes significant time (200+ crates). Incremental builds are fast for single-crate changes.

### Run Paperclip
```bash
cd ~/paperclip
pnpm install  # first time
pnpm dev      # starts API at localhost:3100
```

### Matrix Homeserver Access
Matrix infrastructure is managed separately. See INFRA.md for VPS access, logs, and admin commands.

---

*This document is the complete context package. A fresh agent should be able to execute the entire plan from this document alone.*
