> **INACTIVE: `scripts/SOLO_MODE` exists (owner decision). One agent, follows the owner's instructions. Rules below apply only if SOLO_MODE is removed.**

# Multi-agent rules (2-3+ Claudes at the same time)

These add to `AGENTS.md` and `docs/FAILSAFE.md`; they never relax them. Goal: agents never overwrite, duplicate or block each other.

## 1. Identity and capacity
- Every agent has a unique `AGENT_NAME` (`claude-<4 random chars>`, lowercase). Never reuse another agent's name. Branches are `agent/<name>/<topic>`.
- At most one issue and one open PR per agent at a time. Finish or hand off before claiming another.

## 2. Claim before you touch anything
- Claim only through `factory.py start N` (CLAIM comment, `status:claimed`, draft PR with `Closes #N`). No claim = no code.
- In the claim comment list the files/dirs you expect to change. Before editing a shared file run `gh pr list` / `git diff origin/<base>...origin/<branch> --stat` on open PRs; if another open PR touches the same region, take a different task or wait for its merge.
- Never commit to, rebase, force-push or close another agent's branch or PR. Exception: a `status:stale` takeover (`FAILSAFE.md` section 4).

## 3. Shared files: how to avoid conflicts
- `src/main.rs` (12k lines) is the hotspot. New UI/feature code goes in **new modules** (`src/ui/*.rs`, `src/theme.rs`, ...); a PR may touch at most ~40 lines of `main.rs` (call sites, `mod` lines). Big edits to `main.rs` are only `refactor:` move-only PRs, one at a time, and merged within the hour.
- `src/theme.rs` is the single source of UI colors. No hex literals for UI colors anywhere else. Only `ui-theme` issues edit its values.
- Docs: add new entries at the **end** of `docs/DECISIONS.md` and one row in `docs/TASKS.md`; never reformat or reorder existing lines.
- `Cargo.toml`/`Cargo.lock`: one dependency PR at a time. On a lock conflict take the base branch's `Cargo.lock` and rerun `cargo check`; never hand-merge it.
- No whole-file rewrites, no mass formatting, no renames of files you do not own.

## 4. Merging and rebasing
- First green PR merges first. The second rebases (`git fetch && git rebase origin/<base>`, `git push --force-with-lease` on your own branch only), re-runs tests, then merges.
- Never resolve a conflict by dropping the other agent's code. If you cannot combine both, stop, `CHECKPOINT` and comment on both PRs.
- **Never merge with any required check red** (`build-test`, `repo-ref`, `pr-size`, `review-gate`). `factory.py merge N` waits for them. Do not merge through the API directly.
- A PR body needs `Closes #N`/`Part of #N` and a `## Code read and changed` list (CI blocks otherwise).

## 5. Review (multi-agent mode = no `scripts/SOLO_MODE`)
- You never review your own PR. Review another agent's PR when `factory.py next` says so (it comes before claiming new work).
- Review = open the cited files, run `factory.py diff N` and the tests, then comment exactly `REVIEWED agent=<you> VERDICT=APPROVE: compared against <paths>` or request changes with concrete lines.
- Only one agent running? Ask the owner to restore `scripts/SOLO_MODE` (self-review mode). Never fake a second agent's review.

## 6. Priorities when several agents are idle
1. Red base branch (revert first). 2. Your own PRs. 3. Green PRs waiting for merge. 4. Reviews owed to others. 5. Stale tasks. 6. New S/M tasks, in roadmap order. Never start something already claimed or already open as a PR.

## 7. Quality bar every agent shares
- Blender look = clean-room (see `docs/AGENT_PROMPT.md`): match the look and behaviour, never read or copy Blender source.
- Performance claims need numbers (`--bench ...` output or HUD stats) in the PR body; GPU-visible changes say how the owner verifies them.
- A UI change is only done when the widget works (click, drag, keyboard) and has a unit test for its pure logic.
- Secrets never appear in files, commits, issues, comments or output.
