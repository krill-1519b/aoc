# AoC 2020 progress log

Year run started 2026-12-13. All 25 days had 0 stars at start (verified server-side).
Session: krill-1519b via `.env` AOC_SESSION. Repo: krill-1519b/aoc, branch main.
Helpers: `scripts/aoc.sh` (fetch/submit/verify), `scripts/statement.js`, `scripts/verdict.js`.

**Push on macOS host:** system gitconfig has `osxkeychain` which wins over the repo's
store helper and authenticates as `niklasha` → 403. Push with:
`git -c credential.helper= -c credential.helper='store --file ~/.config/git/krill-credentials' push origin main`

Format: `dayNN | part A | part B | commit | notes`

| day | A | B | commit | notes |
|-----|---|---|--------|-------|
| 01 | 969024 | 230057040 | 59afe9c | hash-set pair/triple scan; both accepted, pushed |
| 02 | 517 | 284 | 50f0eae | occurrence vs position policy; both accepted |
| 03 | 225 | 1115775000 | 334c263 | slope walk; ~3s cooldown between submissions |
| 04 | 202 | 137 | 0cd4833 | passport fields + value validation |
| 05 | 906 | 519 | 7aa0b6f | binary space partitioning |
| 06 | 7283 | 3520 | 3506639 | group union / intersection of yes-answers |
| 07 | 246 | 2976 | 6634f9b | reverse BFS + memoized bag count |
| 08 | 1475 | 1270 | 05f869e | VM loop detect + single nop/jmp flip |
| 09 | 530627549 | 77730285 | 5ea0186 | XMAS preamble + contiguous weakness |
| 10 | 2046 | 1157018619904 | abd0f66 | adapter chain + DP arrangements |
| 11 | 2321 | 2102 | 2593e8e | seating sim: adjacent vs visible rules |
| 12 | 415 | 29401 | d281399 | ship heading vs waypoint navigation |
| 13 | 3385 | 600689120448303 | 592da1a | earliest bus + sequential CRT |
| 14 | 12408060320841 | 4466434626828 | 0b2b875 | v1 value mask / v2 address mask w/ floats |
| 15 | 981 | 164878 | e6a40d4 | memory game, 30M turns |
| 16 | 32842 | 2628667251989 | 5cbb255 | ticket validation + field assignment |
| 17 | 301 | 2424 | dd9b77c | Conway cubes 3D/4D |
| 18 | 3348222486398 | 43423343619505 | 5f7f49a | expr eval: LTR vs addition-first |
| 19 | 226 | 355 | (pending) | monster messages, recursive rules 8/11 |