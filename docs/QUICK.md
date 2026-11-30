# QUICK card: read only this (about 1 minute). Full rules: AGENTS.md, docs/FAILSAFE.md (only if something below is unclear).

> **MULTI-AGENT MODE (default; `scripts/SOLO_MODE` absent).** 2-3 agents work at the same time. Read `docs/MULTI_AGENT.md` (1 minute):
> unique `AGENT_NAME`, one claim at a time, new code in new modules, rebase on conflicts, a different agent reviews your PR.
> If `scripts/SOLO_MODE` exists, only one agent runs: self-review via `factory.py diff` + `factory.py check`. Either way: never push to the base branch, never merge red CI.
> Ready-to-paste prompt for new agents: `docs/AGENT_PROMPT.md`.

Scope: this repo only (infinimesh: GPU-driven procedural subdivision viewport + sculpt, wgpu/winit).
UI goal: look and behave like Blender (clean-room: never read or copy Blender source). Focus: Blender-like UI that works, performance (millions of polygons), sculpt mode, precision, editable-detail storage.

## Start (any Claude, same prompt)
```
export GH_TOKEN=<token>  AGENT_NAME=claude-<4 random chars>      # unique name, lowercase
git clone https://github.com/aymenguentri1/blender_infinimesh && cd blender_infinimesh
python3 scripts/factory.py next        # prints exactly ONE action. Do it. Then run `next` again. Repeat forever.
```
`next` decides: fix broken main > fix my PRs > merge green PRs > (multi-agent: review) > resume a stale task >
claim a new S/M task > plan more tasks when the backlog is empty. You never choose the work yourself.

## Commands (all in `python3 scripts/factory.py`)
start N | checkpoint PR --step 2/5 --done .. --next .. | check | ready PR | diff PR | review PR --paths .. / --changes ".." | merge PR | plan-next | new-issues spec.json

## Iron rules
1. Read the real code before changing it (`scripts/code_map.py [file]`, `sed -n a,bp`). List the files you read/changed under `## Code read and changed` in the PR body; CI `repo-ref` checks they exist. Never describe code from memory.
2. Never push to main. Never force-push except your own branch after a rebase. Never merge red CI.
3. Keep every PR size S (<=150 lines) or M (<=400). Above 600 CI fails (`refactor:` move-only PRs with label `no-behaviour-change`: 1800). Too big: stop, `checkpoint` a split proposal.
4. Push + `checkpoint` after every finished step. You can be cut off any second; unpushed work is lost work.
5. Secrets never go in files, commits, issues or comments.
6. Engine invariants (AGENTS.md section 7) are law: Rust `Uniforms` == WGSL `struct U`; `lists` packing in cull.wgsl == decode in shader.wgsl; edge-level/snap logic stays crack-free. Shader edits must keep `cargo test` (tests/shaders.rs, naga validation) green.
7. No new dependency without the owner's OK (allowed so far: wgpu, winit, glam, bytemuck, pollster, image, fontdue), no third-party code, no Blender code (Blender is GPL; this is a clean-room look-alike). The bundled Inter font (OFL) is the only third-party asset. Ideas from papers are fine, implement them yourself and note the source in `docs/DECISIONS.md`.

## Token budget rules (the factory must be cheap)
- NEVER cat/read src/main.rs whole (230 KB). Use `python3 scripts/code_map.py src/main.rs` then read ranges. Read `docs/ARCHITECTURE.md` once instead of exploring.
- Iterate with `cargo check -q` and `cargo test -q <filter>`. Run `factory.py check` once before `ready`. Never paste long build output.
- No narration, no plans in prose, no summaries. Commit messages and CHECKPOINTs are one or two lines.
- Batch shell commands. Do not re-read a file you just wrote. Do not poll CI: `factory.py merge` waits inside the script.
- Prefer new files/modules over editing hotspots (src/main.rs); touch hotspots minimally and merge fast.
- Tests are mandatory for logic and are your proof (CI has no GPU). Pure functions + unit tests beat GPU code you cannot run.

## Planning (only when `next` says PLAN)
`plan-next` prints the next roadmap area + candidate files. Skim `docs/ARCHITECTURE.md` and the named functions, write spec.json (3-8 children, size S/M, real paths, testable acceptance), `new-issues spec.json`.

## UI reference (binding): `Blender 6.0 UI.html`
- The file `Blender 6.0 UI.html` in the repo root is the single visual and behavioural spec for the app UI. The app UI must look and function exactly like it: layout, areas, header/menu bars, toolbar, properties tabs, outliner, timeline, status bar, spacing, sizes, radii, icons, fonts, colors, hover/press/active/disabled states, dropdowns, tooltips, shortcuts, and every interaction the page shows.
- Use the HTML only as a UI spec: read its markup, CSS values, and interaction behaviour to copy measurements and colors into `src/theme.rs` and into native widgets. Do NOT port its JavaScript or any algorithm; do not embed or render HTML in the app. Write original Rust code.
- Order of work: (1) general look and theme (`src/theme.rs`: palette, sizes, radii, fonts), (2) layout and areas, (3) widgets and states, (4) per-editor panels, (5) behaviour wiring.
- Every UI PR names the HTML section it matches under `## Code read and changed` (e.g. `Blender 6.0 UI.html: .header, .tabs`) and states how the owner can compare it side by side. If the page is ambiguous or lacks something, ask in the issue; never invent a different look.
- A UI PR is not done if any element differs from the HTML in size, color, spacing, or behaviour.
