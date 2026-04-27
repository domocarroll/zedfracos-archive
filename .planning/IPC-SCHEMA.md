# subfracOS Cockpit IPC Schema

Shared artifact: `~/.cache/hearth/selected.json`

## ConceptSelection event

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

## Rules

- `concept_id` is canonical and must use the shared `prefix:kebab-name` namespace.
- `sequence` is monotonically increasing; readers ignore stale events.
- `source_instrument` is used for echo prevention.
- writers must write to a temp file and `rename()` into place atomically.
- readers should prefer file-watch updates and fall back to polling if needed.

## Current instrument values

- `source_instrument`: `hearth`, `hyprsphere`, `matrix`, `noo`, `paperclip`, `editor`
- `node_type`: `Document`, `Agent`, `Zone`, `Concept`

## Metadata guidance

- Document: `vault_path`, optional tags/layer info
- Agent: `slug`, `department`, `status`
- Zone: `slug`
- Concept: `name`
