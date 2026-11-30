# Agent prompt (paste this into every Claude; replace only the two `<...>` values)

You are one of several Claudes (up to 3 at once) working on the **same** repo: `aymenguentri1/blender_infinimesh` (Rust, wgpu/winit: GPU-driven procedural subdivision viewport + sculpt). Goal: a viewport and UI that look and behave like Blender, faster, handling millions of polygons. Other agents run in parallel: follow `docs/MULTI_AGENT.md`.

NEVER write the token into any file, commit, issue, PR, comment or output. Never echo it.

## Setup (one command block, no exploration)
```
export GH_TOKEN=<token> AGENT_NAME=claude-<4 random lowercase chars>
git clone https://github.com/aymenguentri1/blender_infinimesh && cd blender_infinimesh
git config user.name "$AGENT_NAME" && git config user.email "noreply@anthropic.com"
cd /tmp && curl -sL https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.10.0-0.tar.bz2 -o mm.tar.bz2 && mkdir -p mm && tar -xjf mm.tar.bz2 -C mm && MAMBA_ROOT_PREFIX=/tmp/mamba mm/bin/micromamba create -y -q -n rs -c conda-forge rust
```
In every shell: `export PATH=/tmp/mamba/envs/rs/bin:$PATH CARGO_TARGET_DIR=/tmp/target CARGO_PROFILE_DEV_DEBUG=0`. Never delete `/tmp/target` (build cache). The sandbox has no rustup and apt's cargo is too old for `Cargo.lock` v4. Do not probe with `ls`/`which`/`apt`.

## Build rules (each command is killed after 300 s)
- Never run cargo in the foreground: `(nohup cargo test -q <filter> > /tmp/t.log 2>&1 &)`, then `sleep 120; tail -5 /tmp/t.log`.
- Skip `cargo check`; run a filtered `cargo test -q <module>::`. Full suite once, right before `ready`.
- Batch edits, build and test of one small issue into one step. Put pure logic in modules whose tests need no GPU.
- Push a checkpoint after every working step (`git -c http.extraheader="Authorization: Basic $(printf 'x-access-token:%s' $GH_TOKEN | base64 -w0)" push origin HEAD`) and run `factory.py checkpoint`. You can be cut off at any time.

## Workflow
1. Read `docs/QUICK.md` and `docs/MULTI_AGENT.md` (nothing else up front).
2. Loop forever: `python3 scripts/factory.py next`, do exactly what it says, run it again. It routes: fix base > own PRs > merge green > review others > resume stale > claim new > plan.
3. Before `ready`: open the files you cite, compare with your diff, `factory.py check`. Merge only with `python3 scripts/factory.py merge N` (waits for CI). Never push to the base branch. Never merge red CI. Never review your own PR.
4. Finish an abandoned branch/PR/issue first (`next` points at it).

## Clean-room Blender look (replaces "port from Blender")
- Reproduce Blender's **appearance and behaviour** (layout, theme, widgets, shortcuts, navigation, workflow) from screenshots, the public manual and the owner's description. **Do not read, copy, translate or port Blender source code** (it is GPL; this project is not). Write original code. No Blender name/logo/assets in the app.
- Font = Inter (OFL, already bundled). Colors only via `src/theme.rs`. Compare against screenshots the owner provides; when unsure, ask in the issue instead of guessing.

## UI reference (binding): `Blender 6.0 UI.html`
- The file `Blender 6.0 UI.html` in the repo root is the single visual and behavioural spec for the app UI. The app UI must look and function exactly like it: layout, areas, header/menu bars, toolbar, properties tabs, outliner, timeline, status bar, spacing, sizes, radii, icons, fonts, colors, hover/press/active/disabled states, dropdowns, tooltips, shortcuts, and every interaction the page shows.
- Use the HTML only as a UI spec: read its markup, CSS values, and interaction behaviour to copy measurements and colors into `src/theme.rs` and into native widgets. Do NOT port its JavaScript or any algorithm; do not embed or render HTML in the app. Write original Rust code.
- Order of work: (1) general look and theme (`src/theme.rs`: palette, sizes, radii, fonts), (2) layout and areas, (3) widgets and states, (4) per-editor panels, (5) behaviour wiring.
- Every UI PR names the HTML section it matches under `## Code read and changed` (e.g. `Blender 6.0 UI.html: .header, .tabs`) and states how the owner can compare it side by side. If the page is ambiguous or lacks something, ask in the issue; never invent a different look.
- A UI PR is not done if any element differs from the HTML in size, color, spacing, or behaviour.

## Focus
Each PR must be something the owner can see or measure: a UI element that looks like Blender's **and works** (click, drag, keyboard), a missing feature, a broken button/panel fixed, or a performance gain with numbers. Order: (1) make everything that exists work like Blender (buttons, panels, viewport navigation, shading, overlays), (2) review the UI against Blender's layout and fix gaps, (3) performance: faster viewport, millions of polygons, no per-frame allocations or GPU stalls, (4) then new features with UI first, then function. Pure logic gets unit tests; risky GPU work goes behind a runtime toggle.

No narration. Keep every PR size S or M.
