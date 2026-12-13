# Advent of Code

Solutions to Advent of Code puzzles, worked through with Qwen Code.

## Run the same engine with another harness

From the repository root, start an interactive session with any of these commands:

```sh
./harnesses/run codex
./harnesses/run claude
./harnesses/run opencode
```

The launcher reads the selected OpenAI-compatible provider from
`~/.qwen/settings.json`. It reuses the provider's model ID, base URL and
credential from its configured environment variable or `~/.qwen/.env`.
Use Node.js 22.15+ on macOS or Linux and put the chosen CLI on your PATH.
Use `qwen` directly for the Qwen Code baseline.

Pass native CLI arguments after the harness name. For example, to try the
same read-only task in a new session:

```sh
./harnesses/run codex exec --ephemeral --sandbox read-only 'Read Cargo.toml and report the workspace resolver.'
./harnesses/run claude -p --tools Read --allowedTools Read --no-session-persistence 'Read Cargo.toml and report the workspace resolver.'
./harnesses/run opencode run 'Read Cargo.toml and report the workspace resolver.'
```

The engine must support the API used by each client: Responses for Codex,
Messages for Claude Code, and Chat Completions for OpenCode. All three
read the project's [solving rules](QWEN.md). Native system prompts,
compaction, sampling and tool permissions can differ between clients.
The Claude launcher disables Anthropic adaptive thinking and effort options
for compatibility with the LAI Messages endpoint.
For comparisons, start fresh sessions at the same commit, use the same
input and prompt, and keep the loaded model fixed when using a server
model alias such as `default`.

### Codex from the AoC Docker container

The current Docker security profile blocks the Linux namespace Codex uses
for sandboxed shell commands. Run Codex on the Mac against the same
bind-mounted AoC checkout. From the container, use your existing trusted
SSH target for the Mac:

```sh
ssh -t "$MAC_SSH_TARGET" 'cd ~/dev/vibes/aoc && PATH=/opt/homebrew/bin:$PATH ./harnesses/run codex'
```

Claude Code and OpenCode run directly in the container.

## Status

- **2015** — in progress (48 puzzles total, Dec 1–24)
- **2026** — live from 2026-12-01 (daily puzzles, ending mid-December)

## Layout

```
YYYY/
  dayNN/
    solution.<ext>   # solution code
    input.txt        # puzzle input (kept local, never committed)
    notes.md         # brief write-up of the approach (optional)
```

## Inputs

Puzzle inputs are personal and must not be committed (per AoC's terms),
so `**/input*.txt` is gitignored.