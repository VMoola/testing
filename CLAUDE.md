@AGENTS.md

- Start background work as a background task running `claude -p "<task>; slot<n> is already claimed for you" --append-system-prompt-file AGENTS.background.md --output-format stream-json --verbose` from the repo root, logging to agents/slot<n>/logs/<name>.log. When the task exits, remove the slot's lock.
- In a headless session, write commands without loops or variables: Claude Code can't check those against the allowlist, and a headless session can't approve them.
