# Project guide for agents

Advent of Code solutions in Rust, worked puzzle by puzzle. 2015 is the active year
(see `README.md`); each day is a standalone cargo crate under `YYYY/dayNN`.

## Environments — read first

Two contexts work this repo: your macOS Docker **host** and the **container**.
They share the repo (`/Users/niklas/dev/vibes/aoc`, bind-mounted into both) and
the `~/.qwen` dotdir; everything else is per-context:

|            | macOS host              | container                    |
|------------|-------------------------|------------------------------|
| `$HOME`    | `/Users/niklas` (real)  | `/home/niklas` (overlay)     |
| host home  | —                       | mounted at `/Users/niklas`   |
| `~/.config`, `~/.cargo`, `~/.ssh` | real host dirs | container-local overlay — different! |
| `/tmp`     | own                     | own                          |

Consequences: a `~`-based path means something different in each context, so keep
anything persisted (git config included) tilde-relative. Never store required
state in `/tmp`. When in doubt, treat `/Users/niklas/...` paths as the canonical
shared location.

## Git identity & auth — persona only (hard rule)

Every git and GitHub operation in this repo acts as the persona
**Krill `<krill@freemail.toltorp.net>`**, authenticated by the persona PAT in
`~/.config/git/krill-credentials` (mode 600, single line
`https://x-access-token:<PAT>@github.com`). **Do not use the host's default git
configuration here.** The macOS `~/.gitconfig` belongs to the human user (name
`niklas`) and routes github.com through a `gh` CLI helper bound to the human's
own GitHub account, which is not a collaborator on this repo — sessions that
inherit those defaults try them and fail. Concretely:

- No `gh` CLI for this repo, no reliance on global/system credential helpers.
- Repo-scope wiring keeps this correct IF intact: `.git/config` pins
  `user.name`/`user.email` to Krill and
  `credential.helper = store --file ~/.config/git/krill-credentials` (tilde form;
  git expands it per context, so one value works everywhere). Repo scope beats
  global. Before committing/pushing, sanity-check:
  `git config user.name; git config user.email; git config credential.helper`
  and that `~/.config/git/krill-credentials` exists. If any of that is wrong,
  restore those three repo values — do not improvise with env vars or other
  token sources.
- One real PAT file lives on the Mac: `/Users/niklas/.config/git/krill-credentials`.
  Inside the container, `/home/niklas/.config/git/krill-credentials` is a
  **symlink** to it (container `~/.config` is overlay-local; recreate the link
  if it disappears). If it is missing on both sides, re-mint per
  `persona-github-attach` Phase 4 (send BOTH expiry fields or GitHub burns the
  token).
- SSH: key registration from this network reports success but the key never
  actually stores — HTTPS + PAT only.

## Repo layout & gates

- Workspace glob in root `Cargo.toml`: members = `"YYYY/day*"`, resolver 2. Adding a
  day means creating the directory only — no manifest edits needed.
- Solver shape: pure functions taking the raw input text; `main()` loads
  `input.txt` (cwd first, then `CARGO_MANIFEST_DIR`) and prints
  `Part A (…) : value` / `Part B (…) : value`; `#[cfg(test)]` covers **every**
  example printed in the puzzle statement.
- `YYYY/dayNN/input.txt` holds personal input, fetched as **raw bytes** from
  `/YYYY/day/N/input` (there is no HTML wrapper). `.env` holds `AOC_SESSION`.
  Both are gitignored — verify with `git check-ignore -v <paths>` before
  committing. Inputs, session cookies, and tokens never enter git.

## Solving rules

- When you identify a specific bug that could explain the current failure, make
  your next action the smallest test that distinguishes that diagnosis from
  the alternatives. Record the expected and actual result before investigating
  another cause.
- Test vectors must be re-derived from the live puzzle statement, never taken
  from memory (wrong remembered expectations have been caught twice). An
  independent implementation (`md5sum`, a Node script, …) doubles as a
  cross-check and source of truth for expected hashes.
- Cross-check the final answer with a second independent implementation over the
  same input before submitting anything.

## Submit & finalize workflow (full HTTP details: `aoc-solve` skill)

- Answers register only via form POST to `…/YYYY/day/N/answer`
  (`--data "level=1"` / `"level=2"`, cookie + browser UA + referer). The classic
  `GET ?level=&answer=` silently does nothing here — do not rely on it.
- Decisive server-side verification: verdict page says *That's the right
  answer!*, then re-fetch the day page and check the increased
  `star-count">N*` plus Part Two unlock (`id="part2"`). Calendar completion
  spans appear on all days regardless of state — useless evidence.
- Only after both stars: commit explicit paths
  (`git add YYYY/dayNN/Cargo.toml YYYY/dayNN/src/main.rs [Cargo.lock]`), message
  style `AoC YYYY Day NN: <what>`, push to `origin main`
  (`https://github.com/krill-1519b/aoc`). Confirm with remote truth: GitHub API
  branch sha == local HEAD (derive the token with
  `sed -n 's|https://x-access-token:\([^@]*\)@github.com|\1|p' ~/.config/git/krill-credentials`),
  and `git status` clean.

## Toolchain quirks

- Cargo lives at `~/.cargo/bin/cargo` (rustup minimal profile) and is **not on
  PATH** — invoke it by full path. `gcc` is available as linker. (Container-only;
  on the macOS host use whatever toolchain you normally use.)
- No `python3`, `jq`, or `xxd` in the container. Node 22 is available; prefer
  writing a `.js` file over inline shell quoting for any non-trivial scripting.