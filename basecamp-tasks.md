---
foreach:
  task: [hill-chart, scopes-panel, check-ins]
---

# Task: {{ task }}

You are working on SubfracOS, a Zed editor fork focused on brand strategy.

## Context
- We have `brand_vault` crate that parses Obsidian vaults with methodology phases
- We have `brand_vault_panel` for browsing notes with search
- Goal: Add Basecamp-inspired project management features

## Your Task
{% if task == "hill-chart" %}
Implement Hill Chart visualization component for brand projects showing progress through methodology phases (Excavate→Architect→Calibrate→Rebel→Synthesize). Create a new `hill_chart` crate with a Panel that renders an SVG-style hill visualization where notes/projects can be positioned along the curve.
{% elif task == "scopes-panel" %}
Create Scopes Panel to organize notes by client/project with collapsible groups and drag-drop reordering. Create a new `scopes_panel` crate that groups notes from the vault by their frontmatter `client` or `project` field.
{% elif task == "check-ins" %}
Build Check-in system that prompts for daily status updates stored as timestamped notes in the vault. Create a new `check_ins` crate with a panel that shows prompts and creates new markdown files when answered.
{% endif %}

## Technical Requirements
1. Follow GPUI patterns from CLAUDE.md
2. Use Entity/Context/Window patterns (NOT Model/View/AppContext)
3. No `unwrap()` - use `?` or proper error handling
4. Create new crate at `crates/{{ task }}/`
5. Register in workspace/Cargo.toml

## Files to Reference
- `/home/dom/subfracOS/CLAUDE.md` - GPUI guidelines
- `/home/dom/subfracOS/crates/brand_vault/src/brand_vault.rs` - Vault parsing
- `/home/dom/subfracOS/crates/brand_vault_panel/src/brand_vault_panel.rs` - Panel example

Build and test your implementation.
