# Deploy Agent Swarm

Deploy parallel Claude agents using workmux to work on multiple tasks simultaneously.

## Usage

```
/swarm <task-description-or-prompt-file>
```

## Steps

1. **Parse the task specification**
   - If `$ARGUMENTS` is a file path ending in `.md`, use it as prompt file
   - Otherwise, create a temporary prompt file from the arguments

2. **Validate workmux is installed**
   ```bash
   which workmux || cargo install workmux
   ```

3. **Check git status**
   - Ensure working directory is clean or commit pending changes
   - Verify we're in a git repository

4. **Create/update `.workmux.yaml` if needed**
   - Ensure agent config is set to `claude`
   - Configure pane layout for development

5. **Deploy the swarm**
   ```bash
   workmux add <branch-name> --prompt-file <prompt-file> --background
   ```
   - Use `--background` to create windows without switching
   - Branch names derived from task identifiers

6. **Report status**
   ```bash
   workmux list
   tmux list-windows -a
   ```

## Prompt File Format (for multi-agent tasks)

```yaml
---
foreach:
  task: [task-1, task-2, task-3]
---

# Task: {{ task }}

Your task-specific instructions here...
{% if task == "task-1" %}
Specific instructions for task 1
{% elif task == "task-2" %}
Specific instructions for task 2
{% endif %}
```

## Managing the Swarm

```bash
# Attach to tmux to monitor agents
tmux attach -t <session>

# List all worktrees
workmux list

# Merge completed work
workmux merge <branch-name>

# Remove abandoned work
workmux rm <branch-name>
```

## Success Criteria

- [ ] Worktrees created for each task
- [ ] tmux windows spawned with Claude agents
- [ ] Agents receive task-specific prompts
- [ ] `workmux list` shows all branches

## Example

```bash
# Single agent with inline prompt
/swarm "Implement user authentication with OAuth"

# Multi-agent from prompt file
/swarm ./tasks/feature-breakdown.md
```
