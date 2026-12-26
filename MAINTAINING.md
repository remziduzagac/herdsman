# Maintaining herdsman

herdsman is built on [herdr](https://github.com/herdrdev/herdr) and keeps taking in its releases.
herdr's code arrives in two steps: `upstream/import` copies a herdr revision out of a plain clone
and renames it with `upstream/rename`, committing the result on the `herdr-import` branch; a normal
merge then brings it into `dev`. Each import sits on top of the previous one, so git always has a
merge base, and a merge conflicts only where both sides changed the same lines.

## Branches and folders

| Branch | Holds | Written by |
| --- | --- | --- |
| `dev` | herdsman: where work comes together | merges and small commits |
| `test` | herdsman to try out; every push publishes a preview build | fast-forward from `dev` |
| `main` | herdsman as released | fast-forward from `test` |
| `herdr-import` | herdr's code, renamed, one commit per imported revision | `upstream/import` only |
| `<feature>` | one feature or fix, branched from `dev` | you; deleted once merged |
| `merge-v<version>` | one herdr release being merged | you; deleted once merged |

The main checkout stays on `dev`. Feature and merge branches each get a worktree from
`scripts/worktree <name>`, under `~/Projects/worktrees/herdsman/` by default (`WORKTREES_DIR`
overrides it). The helper copies the main checkout's git-excluded `mise.local.toml` and points cargo
at the main checkout's `target/`, so dependencies build once.

herdr itself is a plain clone, `~/Projects/herdr` by default (`UPSTREAM_DIR` overrides it). Make its
`origin` fetch-only with `git remote set-url --push origin no-push`.

The commit-msg hook from `just install-hooks` checks every commit subject, merges included, and CI
checks pull request titles. Give merges a conventional subject:
`git merge -m "feat: <what the branch adds>" <branch>`.

On GitHub, `main` is the default branch, so visitors see the released state, and pull requests
target `dev`. CI runs on pushes to `main` and `dev` and on every pull request.

## Versions

herdsman versions are its own and plain `X.Y.Z`; the updater parses nothing else. They are 0.x and
have nothing to do with herdr's numbers.

- Merging a herdr release or adding a feature bumps the minor version.
- A fix bumps the patch version.
- Each `CHANGELOG.md` entry names the herdr version it is built on. `HERDR_VERSION` in
  `src/build_info/base.rs` holds the same version, which `herdsman --version` prints on its second
  line; a test keeps the two in step.

`just release` refuses a version that is not newer than the newest `v*` tag, and notes without a
"Based on herdr" line.

`upstream/rename` sets the package version in every import to `0.0.0`, so herdr's version bumps never
conflict with herdsman's. herdr's real version is in each import commit's `Version:` line.

herdr's numbers stay herdr's: plugin manifests name them as `min_herdr_version`, which herdsman
checks against `HERDR_VERSION` ("Plugin minimum versions" below), and the docs name them as herdr
versions, such as "Herdr 0.9.2".

herdsman 1.0.0 and 1.1.0 were withdrawn when herdsman moved to 0.x, before anyone else had
installed them; 0.1.0 carries everything they had.

## Licence

herdr is licensed under Apache 2.0, which lets herdsman modify and redistribute it, and herdsman
keeps that licence. Licences can change between releases: herdr moved from AGPL-3.0-or-later to
Apache 2.0 on 2026-07-22. herdsman may take a revision only under terms it can keep.

`upstream/import` compares every licence file in herdr's tree, vendored code included, and the
`license` field of every crate with the previous import, and stops when any differ. Read the
change, then either import again with `--accept-license-change` or stay on the previous herdr
release. A changed licence for vendored code also means updating `NOTICE` and the About page
(`docs/next/website/src/content/docs/about.mdx`).

## Taking a herdr release

Commands without a `cd` run in the main checkout, on `dev`. Agents follow the `herdsman-maintain`
skill, whose `MERGE-HERDR.md` walks these steps.

### 1. See what changed

```bash
git log -1 --format=%b herdr-import          # Upstream: the last imported commit
git -C ~/Projects/herdr fetch --tags origin
git -C ~/Projects/herdr log --oneline <last>..v0.9.4
git -C ~/Projects/herdr diff --stat <last>..v0.9.4 -- src/layout.rs src/persist \
  src/ui/panes.rs src/app/api src/client/shell src/config src/input src/cli src/api
```

Upstream commits touching `src/layout.rs`, `src/persist/` or `src/ui/panes.rs` deserve a read first:
those carry the core of stacks. Elsewhere herdsman mostly adds lines to lists.

The import drops some herdr files (`DROP` in `upstream/rename`). Anything worth taking from them,
such as a CI improvement in a dropped workflow, is a hand edit:
`git -C ~/Projects/herdr diff <last>..v0.9.4 -- .github CHANGELOG.md`.

### 2. Import

```bash
upstream/import v0.9.4
```

It changes no files in the checkout, only the `herdr-import` branch, and does nothing if that
revision is already there.

It stops when herdr's licensing changed since the previous import ([Licence](#licence)).

It also stops if the name `herdr` survives the rename anywhere, and prints where: a new casing, say,
or a new URL form, and warns when a `DROP` entry no longer exists, which means herdr moved a file.
Teach `upstream/rename` the case, commit that on `dev`, and import again.

### 3. Merge

```bash
scripts/worktree merge-v0.9.4
cd ~/Projects/worktrees/herdsman/merge-v0.9.4
git merge -m "chore: merge herdr 0.9.4" herdr-import
```

Steps 3 to 5 run in that worktree. `git merge --abort` returns to the start. During a merge
`--ours` is herdsman and `--theirs` is the import. Resolve conflicts by kind:

- **Generated schema**, `docs/next/api/herdsman-api.schema.json`: take either side and regenerate it
  in step 4. Never merge it by hand.
- **Config reference**, `docs/next/website/src/data/config-reference.json`: take theirs, then re-add
  the seven stack entries: `keys.focus_stacked`, `keys.next_stacked`, `keys.previous_stacked`,
  `keys.stack_pane`, `keys.close_stacked`, `ui.stack_strip_position` and `ui.stack_strip_separator`;
  the two equalize entries, `keys.equalize_widths` and `keys.equalize_heights`; the three presets
  entries, `presets.workspace`, `presets.worktree` and `presets.projects`; and the two update entries,
  `update.auto.handoff` and `update.auto.integrations`.
  `just maintenance-test` fails until they are back.
- **Lists both sides extend**, such as the `Method` enum, method names, `CLIENT_SHELL_METHODS`,
  keybinding tables and defaults: keep both. `CLIENT_SHELL_METHODS` must stay sorted.
- **herdr edits a line stacks changed**: keep herdr's change and re-apply the stack logic.
- **herdsman's own edits to herdr files**, listed below: keep herdsman's side.

Then check that no herdr name came back in through a resolution:

```bash
upstream/rename check .
```

### 4. Rebuild the generated parts

```bash
ZIG=true cargo check --locked --all-targets   # fast; the compiler lists every new match site
HERDSMAN_UPDATE_API_SCHEMA=1 just test-one generated_protocol_schema_artifact_is_current
```

A new upstream `match` on `Node`, `LayoutSnapshot`, `LayoutNode`, `PaneMoveDestination` or
`PendingEndpointKind` shows up as a compile error; add the stack arm as the neighbouring code does.

### 5. Check

```bash
just lint
just test
```

Failures that come from the rename rather than from real bugs:

- **A pinned hash or width** of text that contained the old name: a new herdr test, or one of the
  re-pinned values below. The assertion prints the new value; pin it.
- **`advertised_client_shell_method_shapes_stay_at_the_v1_contract`**: if it fails on one of
  herdsman's methods, a shared parameter type changed; update its pinned digest in
  `src/server/client_commands/fork_methods.rs`. If it fails on a herdr method whose enum carries the
  name, re-pin it in the fixture. Other shape changes are herdr's own.
- **Test data the rename changed only in part**, such as an owner name in upper case where
  `upstream/rename` maps only the lower case: teach `upstream/rename` the case and re-pin the test
  by hand until the next import brings the renamed text.

### 6. Changelog, promote

herdsman skips herdr versions, so its notes carry herdr's for every version since the last merge:

```bash
upstream/changelog 0.9.4 --write
```

This adds a "Based on herdr 0.9.4" line to the `## Unreleased` section of `CHANGELOG.md`, and
herdr's notes for each version after the one the previous "Based on herdr" line names, each under a
"From herdr" heading. The notes are renamed like the code; issue numbers and credits link to herdr's
GitHub, and docs links to herdsman's page of the same name. It prints every herdr.dev link it changed
or kept. Read the result: herdr's notes describe herdr, so edit what herdsman does differently. Drop
`--write` to print the notes instead.

Then set `HERDR_VERSION` in `src/build_info/base.rs` to the new herdr version, as the script reminds
you; a test compares it with the "Based on herdr" line.

herdsman's version is set when releasing, by `just release`. Then:

```bash
git commit                                   # in the worktree
cd ~/Projects/herdsman
git merge merge-v0.9.4
git worktree remove ~/Projects/worktrees/herdsman/merge-v0.9.4 && git branch -d merge-v0.9.4
git fetch . dev:test                         # when it has been used for a while
git fetch . test:main
```

`git fetch . dev:test` moves `test` to `dev` without leaving `dev`, and refuses anything but a
fast-forward. If it refuses because a fix landed on `test` or `main` directly, check that branch out
and merge instead.

## What the rename does

`upstream/rename` explains itself in its header. In short, it:

- drops herdr's own project files: its README, contribution policy, sponsors, logo, maintainer lists,
  issue templates, herdr-only workflows, changelogs, release manifests, versioned and translated
  docs, and release tooling;
- turns links to herdr's tracker into plain "base project issue #N" references, because herdsman's
  tracker has no such issues. "Upstream" is avoided there, because the vendored libraries' notes
  already use it for their own projects;
- renames every `HERDR`, `Herdr` and `herdr`, in contents and in paths, and points `herdr.dev` and
  `herdrdev` at herdsman's placeholders. A plugin manifest's `min_herdr_version = ...` keeps herdr's
  key, because its value is a herdr release;
- sets the package version to `0.0.0` and runs `cargo fmt`.

## herdsman's edits to herdr files

herdsman's features keep their logic in herdsman's own files and touch herdr files only through
small hooks marked `// fork: <feature>` (`# fork:` in Python); the `herdsman-maintain` skill in
`.agents/skills/` describes how. `rg '(//|#) fork:'` lists every hook, and `git diff --diff-filter=A
--name-only herdr-import -- src` every herdsman file. herdsman's own state on `AppState` lives in
its one field, `fork` (`src/app/state/fork.rs`). When a merge conflicts in one of these files, keep
herdsman's side.

| File | herdsman's change |
| --- | --- |
| `AGENTS.md` | herdr's governance and release-process sections removed; Scope and Docs rewritten; a Blueprint section |
| `build.rs` | herdr's contributor-policy warning removed |
| `justfile` | herdr's release recipes and their tests removed; herdsman's `release` and `screenshots` recipes added |
| `distribution/latest.json` | herdsman's own manifest, written by herdsman's releases |
| `docs/next/website/src/content/docs/install.mdx` | herdsman's install channels and preview channel |
| `docs/next/website/src/content/docs/add-herdsman-support.mdx` | "Herdr 0.9.2" until the next import |
| `docs/next/website/src/content/docs/{persistence-remote,session-state}.mdx` | system packages named with the other package managers |
| `docs/next/website/src/content/docs/plugins.mdx` | example repository not published yet; "Sharing plugins" replaces the marketplace and says herdr's plugins are not supported; "Herdr 0.7.3" until the next import |
| `docs/next/website/src/content/docs/index.mdx` | a Stacked panes card replaces the marketplace card; a What herdsman adds card; a screenshot; themed herdsman hero logos; the title and description |
| `docs/next/product-announcement.json` | herdsman's own; `null` until a release announces something |
| `src/update.rs` | fake-update notes read herdsman's `0.1.0` changelog section; `/usr/bin` installs count as system packages |
| `src/checksum.rs` | the test's SHA-256 re-pinned |
| `src/app/mod.rs` | a test's stale saved version re-pinned below herdsman's own 0.x version |
| `src/api/server.rs` | test socket prefix shortened to `hs-`; the longer name overflowed macOS's 104-byte socket path limit |
| `src/ui/text.rs` | the truncation test's width widened for the longer name |
| `tests/fixtures/endpoint-method-shapes-v1.json` | `pane.split` and `pane.input.set` re-pinned |
| `src/cli/plugin.rs` | a test's upper-case owner re-pinned; `upstream/rename` maps it now, so drop at next import |
| `Cargo.lock` | `rand` 0.8.6 for GHSA-cq8v-f236-94qc; take herdr's version once it is 0.8.6 or later |
| `skills/herdsman/SKILL.md` | stacks, worktree sections and equal pane sizes sections |

### Stacks

Stacks live in herdsman's own files: `ui/stack_strip.rs`, `client/shell/stack_marks.rs`,
`client/shell/tests/stacks.rs`, and a `stack.rs` child module beside each herdr module they extend,
such as `layout/stack.rs` and `app/api/panes/stack.rs`. The herdr files below carry only hooks marked
`// fork: stacks`.

| Area | Files |
| --- | --- |
| Layout core | `layout.rs` |
| Persistence | `persist/snapshot.rs`, `persist/restore.rs` |
| Layout API | `api/schema/panes.rs`, `app/api/layouts.rs` |
| Methods | `api/schema.rs`, `api/schema/response.rs`, `api/mod.rs`, `api/server.rs` |
| Handlers | `app/api.rs`, `app/api/panes.rs` |
| Advertising | `server/client_commands.rs` |
| Layout pass after a request | `server/headless/client_views.rs` |
| Rendering | `ui.rs`, `ui/panes.rs` |
| Done and idle | `app/actions.rs`, `workspace.rs` |
| Config | `config/model.rs`, `config/keybinds.rs`, `app/state.rs`, `app/mod.rs` |
| Input | `input/keybindings.rs`, `input/keybind_help.rs`, `client/shell/actions.rs` |
| Strip clicks | `client/shell/mouse.rs` |
| Navigator | `client/shell.rs`, `client/shell/state.rs`, `client/shell/overlay_input.rs` |
| Navigator rows | `client/shell/aggregate_navigation.rs`, `client/shell/worktrees.rs` |
| CLI | `cli/pane.rs`, `cli/spec.rs` |
| Test wiring | `client/shell/tests/mod.rs`, `…/tests/graphics.rs`, `…/tests/popup_focus_projection.rs` |
| Server test wiring | `server/headless/tests/mod.rs` |
| Generated | `docs/next/api/herdsman-api.schema.json` |
| Docs data | `docs/next/website/src/data/config-reference.json` |

The lines stacks change rather than add are few: the `split_slot` calls in `layout.rs`, the
visibility checks in `app/actions.rs` and `workspace.rs`, and the press method in
`client/shell/mouse.rs`.

Stacks add five JSON API methods (`pane.stack`, `pane.focus_stacked`, `pane.focus_stacked_at`,
`pane.focus_stack_strip`, `pane.stacks`) and a `stack` destination for `pane.move`, advertised to
client shells with frozen shapes. No bincode struct, frozen codec or `PROTOCOL_VERSION` changed:
`ClientShellSnapshot` also travels as positional bincode, so stack data is fetched through the new
methods instead.

### Worktree groups

Sections, named groups of a repository's linked worktrees, are called worktree groups in the code,
the API, the saved file and the hook markers, their first name. People see "sections" because
herdr already calls a repository with its worktrees a worktree group. They live in herdsman's own
files:

- `app/state/fork/worktree_groups.rs`: the groups, by checkout path, saved as
  `worktree-groups.json` in the session's data directory rather than in herdr's session format;
- `app/api/workspaces/worktree_groups.rs` and `api/schema/workspaces/worktree_groups.rs`: the
  `workspace.set_worktree_group` method;
- `cli/workspace/worktree_groups.rs` and `cli/spec/worktree_groups.rs`: `herdsman workspace section`,
  with `group` as its alias;
- `client/shell/sidebar/worktree_groups.rs`: ordering, headers, clicks and the name prompt, with its
  tests in `client/shell/tests/worktree_groups.rs`; `client/shell/fork.rs` holds herdsman's click
  targets.

The herdr files below carry hooks marked `// fork: worktree groups`.

| Area | Files |
| --- | --- |
| Method | `api/schema.rs`, `api/schema/workspaces.rs`, `api/mod.rs`, `api/server.rs`, `app/api.rs` |
| Handler and advertising | `app/api/workspaces.rs`, `server/client_commands.rs` |
| Group token and saving | `app/creation.rs`, `app/mod.rs` |
| CLI | `cli/workspace.rs`, `cli/spec.rs` |
| Sidebar | `client/shell/sidebar.rs`, `client/shell/endpoint_sidebar.rs`, `client/shell/mouse.rs` |
| Hit map | `client/shell.rs`, `client/shell/state.rs` |
| Menu and prompt | `client/shell/state.rs`, `client/shell/context_menu.rs`, `client/shell/overlay_input.rs` |
| Test wiring | `client/shell/tests/mod.rs`, `client/shell/tests/endpoints.rs` |
| Docs | `configuration.mdx`, `cli-reference.mdx`, `socket-api.mdx` |

A group reaches clients as its members' `worktree_group` workspace token, so no snapshot field, wire
format or `PROTOCOL_VERSION` changed. `workspace_entries` still returns one entry per workspace,
ordered by group and without the hidden members of a collapsed group; the header rows exist only in
the two expanded sidebar renderers, drawn as extra lines of a neighbouring entry.

### Equal pane sizes

`prefix+|` and `prefix+_` give a tab's columns equal widths or its rows equal heights. The logic
lives in herdsman's own files:

- `layout/equalize.rs`: the ratios, and their tests;
- `app/api/layouts/equalize.rs` and `api/schema/panes/equalize.rs`: the `layout.equalize` method;
- `cli/tab/equalize.rs` and `cli/spec/equalize.rs`: `herdsman tab equalize`;
- `client/shell/actions/equalize.rs`: the keys as `layout.equalize` requests for the shown tab.

The herdr files below carry hooks marked `// fork: equalize`.

| Area | Files |
| --- | --- |
| Layout core | `layout.rs` |
| Method | `api/schema.rs`, `api/schema/panes.rs`, `api/schema/response.rs`, `api/mod.rs` |
| Handler | `api/server.rs`, `app/api.rs`, `app/api/layouts.rs` |
| Advertising and geometry | `server/client_commands.rs`, `server/headless/client_views.rs` |
| Config | `config/model.rs`, `config/keybinds.rs` |
| Input | `input/keybindings.rs`, `input/keybind_help.rs`, `client/shell/actions.rs` |
| CLI | `cli/tab.rs`, `cli/spec.rs` |
| Generated | `docs/next/api/herdsman-api.schema.json` |
| Docs data | `docs/next/website/src/data/config-reference.json` |
| Docs | `keyboard.mdx`, `cli-reference.mdx`, `socket-api.mdx` |

`layout.equalize` is a JSON method advertised to client shells, its shape pinned in
`server/client_commands/fork_methods.rs`. No bincode struct, frozen codec or `PROTOCOL_VERSION`
changed. A client attached to a server without the method shows "Action unavailable" for the keys.

### Tab presets

A tab's layout saved under a name in `~/.config/herdsman/presets/<name>.toml` and opened again as a new
tab. The logic lives in herdsman's own files:

- `app/api/layouts/presets.rs`: the `preset.*` methods, saving from `layout.export`'s tree and loading
  through `layout.apply`, then typing each pane's command into its shell; `preset.edit` opens the file in
  the server's `$VISUAL` or `$EDITOR` in a popup pane;
- `app/api/layouts/presets/file.rs` and `presets/store.rs`: the TOML file and the folder of them;
- `api/schema/panes/presets.rs`: the methods' types;
- `cli/presets.rs` and `cli/spec/presets.rs`: `herdsman preset`, whose `edit` opens the file in `$VISUAL` or
  `$EDITOR` and then asks the server to read it again;
- `platform/editor.rs`: the editor choice, `$VISUAL`, then `$EDITOR`, else `vi` or Notepad, which both
  `preset.edit` and `herdsman preset edit` use;
- `client/shell/presets.rs`, `client/shell/presets_overlay.rs` and `client/shell/tests/presets.rs`: the
  presets list on `prefix+t` (`keys.presets`), the tab menu's "Save tab as preset..." and "New tab from
  preset...", and the save, replace and rename prompts, which reuse the rename overlay. The list's rows and
  search box reuse the worktree picker's click targets, which only one list fills at a time.
- `config/presets.rs`: the `[presets]` section, the presets new workspaces start from, and `preset.default`'s
  lookup: a repository's own setting, then the general one;
- `cli/presets/create.rs`: `--preset` and `--param` on `workspace create`, `worktree create` and
  `worktree open`, taken out before herdr's parser runs, checked with `preset.apply` on an empty tab id, and
  applied with `preset.apply` once the create request answers;
- `client/shell/presets/creation.rs` and its tests in `client/shell/tests/presets/creation.rs` and
  `creation/`: the preset choice in the new-workspace, New worktree and Open worktree... flows, which reuses
  the presets list and applies the choice to the tab the create request answers with.

A new workspace starts from a preset in two steps, because herdr's `workspace.create`, `worktree.create` and
`worktree.open` are frozen: the client creates the workspace as before, then sends `preset.apply` for the tab
in the answer. A client attached to a server without `preset.default` and `preset.apply` shows no choice.

The `preset.*` methods are advertised to client shells, their shapes pinned in
`server/client_commands/fork_methods.rs`. No bincode struct, frozen codec or `PROTOCOL_VERSION` changed.

The herdr files below carry hooks marked `// fork: presets`.

| Area | Files |
| --- | --- |
| Method | `api/schema.rs`, `api/schema/panes.rs`, `api/schema/response.rs`, `api/mod.rs` |
| Handler | `api/server.rs`, `app/api.rs`, `app/api/layouts.rs` |
| Advertising and geometry | `server/client_commands.rs`, `server/headless/client_views.rs` |
| Editor | `platform/mod.rs` |
| CLI | `cli.rs`, `cli/spec.rs`, `cli/target.rs` (forwarding with `--machine`, all but `edit`) |
| CLI `--preset` | `cli/runtime.rs` (applying the preset to a create command's answer) |
| Config | `config.rs`, `config/io.rs`, `config/model.rs` (the `[presets]` section and `keys.presets`) |
| Keys | `config/keybinds.rs`, `input/keybindings.rs`, `input/keybind_help.rs` |
| Client state | `client/shell.rs`, `client/shell/state.rs`, `client/shell/actions.rs` |
| Client input | `client/shell/overlay_input.rs`, `client/shell/input.rs`, `client/shell/mouse.rs` |
| Menu and drawing | `client/shell/context_menu.rs`, `client/shell/overlays.rs`, `client/shell/worktrees.rs` |
| Creation choice | `client/shell/composition.rs` (drawing the preset row in the creation forms) |
| Test wiring | `client/shell/tests/mod.rs` |
| Generated | `docs/next/api/herdsman-api.schema.json` |
| Docs data | `docs/next/website/src/data/config-reference.json` |
| Docs | `keyboard.mdx`, `configuration.mdx` (its popup example moved from `prefix+t` to `prefix+u`) |
| Docs, sections | `cli-reference.mdx`, `socket-api.mdx` (Tab presets), `skills/herdsman/SKILL.md` |

The presets page, `presets.mdx`, is herdsman's own, in the sidebar after the stacks page.

### Update and handoff

The update dialog, automatic mode and the client's return after a handoff live in herdsman's own files:

- `update/handoff.rs`: what a running server needs from the updater: whether the install updates itself,
  installing the newest release over the binary it started from, and describing a binary on disk through its
  `status client --json`;
- `app/state/fork/update.rs`: the server's update state and the decisions on it, with their tests;
- `server/headless/update.rs`: the `update.*` methods, the binary check on the server loop, and automatic mode;
- `api/schema/server/update.rs`: the methods' types;
- `config/auto_update.rs`: the `[update.auto]` table;
- `client/reload.rs`: a local client that loses its server to a handoff waits for the new one and starts again
  from the binary on disk;
- `client/shell/fork/update_dialog.rs` and `client/shell/fork/update_dialog/status.rs`: the dialog's state, its
  `update.*` requests and polling; `client/shell/update_dialog_overlay.rs` draws it; its tests are in
  `client/shell/tests/update_dialog.rs`.

The herdr files below carry hooks marked `// fork: update-handoff`.

| Area | Files |
| --- | --- |
| Updater | `update.rs` |
| Method | `api/schema.rs`, `api/schema/server.rs`, `api/schema/response.rs`, `api/server.rs` |
| Server | `server/headless.rs` (requests, input, the loop tick), `app/runtime.rs` (the loop's next wakeup) |
| Advertising | `server/client_commands.rs` |
| Config | `config.rs`, `config/model.rs` (`[update]` gains `auto`) |
| Client | `client/mod.rs` |
| Client state | `client/shell/state.rs`, `client/shell/endpoints.rs`, `client/shell/actions.rs` |
| Client input | `client/shell/{input,input_source,mouse,overlay_input}.rs` |
| Bar, menu and dialog | `client/shell/{composition,global_menu,overlays,worktrees}.rs` |
| Test wiring | `client/shell/tests/mod.rs` |
| Generated | `docs/next/api/herdsman-api.schema.json` |
| Docs data | `docs/next/website/src/data/config-reference.json` |
| Docs | `install.mdx` (a pointer to `updates.mdx`), `socket-api.mdx` (Updates), `astro.config.mjs` (sidebar) |

The `update.*` methods are JSON methods advertised to client shells, their shapes pinned in
`server/client_commands/fork_methods.rs`. No bincode struct, frozen codec or `PROTOCOL_VERSION` changed. A client
attached to a server without them keeps today's "update ready" label and notice.

### Layout items in the pane menu

A pane's right-click menu offers Stack here, Equal widths and Equal heights after Split down. The
items live in `client/shell/pane_menu.rs`, with their tests in `client/shell/tests/pane_menu.rs`; the
client sends the existing `pane.stack` and `layout.equalize`, and shows an item only when the server
advertises its method. Equal widths needs a side-by-side split in the shown tab, and Equal heights a
split above and below.

The herdr files below carry hooks marked `// fork: pane menu`.

| Area | Files |
| --- | --- |
| Menu | `client/shell.rs`, `client/shell/state.rs`, `client/shell/context_menu.rs` |
| Test wiring | `client/shell/tests/mod.rs` |

### The agent skill with the integrations

Installing the Claude Code, Codex or OpenCode integration also writes the skill the binary embeds
(`skills/herdsman/SKILL.md`, which `herdsman --skill` prints) into that agent's `skills/herdsman/`,
and uninstalling removes it. `herdsman update` runs the binary it installed with `integration status
--outdated-only`, which rewrites older herdsman skills, so an update brings the skill along. A link,
or a skill whose front matter names another skill, is left alone. The logic and its tests live in
`integration/skill.rs`.

The herdr files below carry hooks marked `// fork: skill install`.

| Area | Files |
| --- | --- |
| Install and uninstall | `integration/mod.rs`, `integration/actions.rs` |
| Refresh and status | `cli/integration.rs` |
| Docs | `agent-skill.mdx`, `integrations.mdx`, `cli-reference.mdx` |

### Plugin minimum versions

A plugin manifest may name the herdr release it needs, `min_herdr_version`, the herdsman release it
needs, `min_herdsman_version`, or both. `upstream/rename` keeps herdr's manifest key, so herdr's
plugins and the manifests in herdr's tests and docs carry herdr's numbers under herdr's name.

- `build_info/base.rs`: `HERDR_VERSION`, the herdr release herdsman is built on, and the
  `based on herdr X.Y.Z` line `herdsman --version` prints below the version. Each herdr merge
  updates it; its test compares it with `CHANGELOG.md`'s newest "Based on herdr" line.
- `app/api/plugins/manifest/plugin_versions.rs`: the check, with its tests. Errors reuse the codes of
  herdr's `min_herdsman_version` check.

Both files name herdr, so `upstream/rename` keeps them (KEEP). The herdr files below carry hooks
marked `// fork: plugin versions`.

| Area | Files |
| --- | --- |
| Manifest and check | `app/api/plugins/manifest.rs`, `build_info.rs` |
| Plugin info field | `api/schema/plugins.rs` |
| Plugin info in tests | `api/schema/tests.rs`, `app/api/worktrees.rs`, `cli/plugin.rs`, `persist/plugin_registry.rs` |
| `--version` | `main.rs` |
| Docs | `plugins.mdx`, `socket-api.mdx` |

### Missing plugin manifest

herdsman does not support plugins written for herdr. Linking or installing a folder that has no
`herdsman-plugin.toml` names the missing file, and says so when the folder holds a `herdr-plugin.toml`.
`app/api/plugins/manifest/missing.rs` builds the error, keeping herdr's `plugin_manifest_not_found` code,
and holds the tests. It names herdr, so `upstream/rename` keeps it (KEEP). `app/api/plugins/manifest.rs`
carries the hooks, marked `// fork: missing manifest`.

### Agents panel collapse

The agents panel collapses to its header, from a click on its title or `keys.toggle_agent_panel`
(`prefix+a`), and `[ui] agent_panel_start_collapsed` sets how a client starts. The state is the client's,
in `client/shell/fork.rs` (`ForkState`), not persisted. `client/shell/sidebar/agents_collapse.rs` gives the
spaces list the rows the panel gives up, draws the `▾`/`▸` mark after herdr's title and toggles; the tests
are there and in `client/shell/tests/agents_collapse.rs`. The herdr files below carry hooks marked
`// fork: agents collapse`.

| Area | Files |
| --- | --- |
| Config | `config/model.rs`, `config/keybinds.rs`, `main.rs` (the commented template) |
| Input | `input/keybindings.rs`, `input/keybind_help.rs`, `client/shell/actions.rs`, `client/shell/mouse.rs` |
| Client state | `client/shell/state.rs`, `config.rs`, `render.rs`, `composition.rs` |
| Sidebars | `client/shell/sidebar.rs`, `client/shell/endpoint_sidebar.rs` |
| Tests | `client/shell/tests/mod.rs` |
| Docs data | `docs/next/website/src/data/config-reference.json` |
| Docs | `configuration.mdx`, `keyboard.mdx` |

Nothing goes over the wire: no method, codec or `PROTOCOL_VERSION` changed. The mark is left out when
the title row has no free cell for it, as on a narrow sidebar.

### Tokyo Night styles

`app/state/tokyo_night.rs` holds the official tokyonight.nvim palettes for the night, storm, moon and day
styles, and maps each onto herdsman's palette the same way. herdr's `tokyo_night()` and
`tokyo_night_day()` in `app/state.rs` build from it instead of their own colours, so herdr's tests
still compare against them; keep herdsman's one-line bodies when a merge conflicts there. The herdr
files below carry hooks marked `// fork: themes`.

| Area | Files |
| --- | --- |
| Palettes and names | `app/state.rs`, `config/theme.rs` |
| Light and dark pairs | `app/mod.rs` |
| Docs | `configuration.mdx` |

## Releasing

A release is a `vX.Y.Z` tag on `main`. Pushing it starts `.github/workflows/release.yml`, which
builds the five binaries (Linux and macOS on x86_64 and aarch64, and the Windows zip), creates the
GitHub release with the version's `CHANGELOG.md` section as its notes and `LICENSE` and `NOTICE`
beside the binaries, commits the new
`distribution/latest.json` to `main` and `dev`, redeploys GitHub Pages through `pages.yml`, and
updates the Homebrew formula.

1. **Write the notes.** Under `## Unreleased` in `CHANGELOG.md`, or under `## [X.Y.Z] - Unreleased`
   once the version is known. Name the herdr version the release is built on; `upstream/changelog`
   does that when a herdr release is merged.
2. **Check CI** passed on the `dev` commit you will release.
3. **Rehearse, if anything in the build changed.** This builds everything into a private draft
   release, to try the binaries before anyone else can see them:

   ```bash
   gh workflow run release.yml --ref dev -f version=X.Y.Z
   gh release list                       # the draft is vX.Y.Z-rehearsal.<run>
   gh release delete vX.Y.Z-rehearsal.<run> --yes
   ```

   `X.Y.Z` here is the version `Cargo.toml` has now, not the one being released: `just release`
   sets the new version, and the rehearsal checks the two agree. It rehearses the builds and the
   draft release; Linux packages, `latest.json` and the Homebrew formula only run for a real
   release, and `gh workflow run linux-packages.yml -f version=X.Y.Z` tries the packages for an
   existing release.

4. **Release:**

   ```bash
   just release X.Y.Z
   ```

   `scripts/release` dates the notes, sets the version in `Cargo.toml` and `Cargo.lock`, commits
   `release: vX.Y.Z`, tags it, fast-forwards `test` and `main`, and pushes all of them at once.
   Pushing `test` also publishes the release commit as a preview, so the preview channel never
   falls behind stable.
5. **Watch the workflow**, then `git pull` on `dev` to pick up the manifest commit it made.
6. **Check the packages.** The release workflow's last job waits for the release's Pages deploy,
   then starts `packages.yml`, which installs the release through the install script, the Homebrew
   tap, mise, Nix and the apt, dnf and pacman repositories on clean machines. A Pages deploy in the
   middle of a release, such as the one the release's push to `main` starts, skips its run. Run it
   by hand with `gh workflow run packages.yml`.

Pages serves `latest.json`, the install scripts, the agent guide and the agent-detection catalog
from `main`'s `distribution/` folder. A push to `main` that changes that folder redeploys it too.

### Linux packages and repositories

`linux-packages.yml` turns each release's two Linux binaries into `.deb`, `.rpm` and Arch packages
(`packaging/linux/nfpm.yaml`), signs the `.rpm` and Arch ones, and attaches them to the release. The
Release workflow calls it; run it by hand to package an earlier release:
`gh workflow run linux-packages.yml -f version=X.Y.Z`, then `gh workflow run pages.yml`.

Every Pages deploy rebuilds the apt, dnf and pacman repositories from the packages of the last five
releases (`scripts/package-repos`) and signs them. The signing key is the `PACKAGES_SIGNING_KEY`
secret, an RSA key with fingerprint `971C0D3C67E66F3C70BCCBF97E19E7816ABF24EF`; its public half is
`distribution/herdsman.asc`. The maintainer keeps the private key and its revocation certificate
offline. To replace the key, generate a new one, update the secret and `distribution/herdsman.asc`,
and update the fingerprint in the install guide, `packages.yml` and here. Users must then import the
new key, so announce it in the changelog.

### Homebrew

The Homebrew formula lives in [remziduzagac/homebrew-tap](https://github.com/remziduzagac/homebrew-tap).
The release workflow regenerates it with `scripts/homebrew-formula` and pushes it with a deploy key
that can write to that repository only, stored here as the `HOMEBREW_TAP_DEPLOY_KEY` secret of the
`homebrew-tap` environment, which only runs for `v*` tags can use. A ruleset on the tap's `main` blocks
force pushes and deletion. Replace the key once a year: add a new deploy key with write access to the
tap, set it as the environment's secret, and delete the old key.

## Previews

Pushing `test` starts `.github/workflows/preview.yml`. It builds the five binaries stamped as preview
builds (`herdsman --version` prints `X.Y.Z-preview.<build id>`, the build id being the commit date
and short hash), publishes them as the GitHub pre-release `preview-<build id>` with a
`build-info.json`, deletes all but the newest ten previews, and redeploys Pages, where
`scripts/preview-manifest` turns them into `preview.json` and the newest preview's commit gets its
documentation built at `/herdsman/docs/preview/`.

```bash
git fetch . dev:test && git push origin test       # publish what dev has as a preview
```

Machines installed with the install script follow previews after `herdsman channel set preview`;
`herdsman update` installs the newest, and attaching to a remote machine installs the same build
there. Pre-releases never reach the package repositories, the Homebrew tap or `latest.json`.

## The documentation site

`docs/next/website` is an Astro Starlight project that builds the pages in
`docs/next/website/src/content/docs`. Every Pages deploy publishes it twice: `main`'s at
<https://remziduzagac.github.io/herdsman/docs/>, and the newest preview's, from that preview's
commit, at <https://remziduzagac.github.io/herdsman/docs/preview/> with a banner pointing back to
the stable docs. A push to `main` that changes `docs/next/` starts a deploy, and so does every
published preview or release. There are no copies of the docs per version: the branch, or the
preview's commit, decides which docs a build shows, and `docs/next` is simply the folder herdr keeps
them in.

```bash
cd docs/next/website
npm ci
npm run dev      # live preview at http://localhost:4321/herdsman/docs/
npm run build    # the site in dist/; fails on any broken internal link
HERDSMAN_DOCS_CHANNEL=preview npm run build    # the preview build, for /herdsman/docs/preview/
```

The pages link to each other as `/docs/<page>/`, as herdr's site did, and load files from `public/`
as `/assets/<file>`; `scripts/rebase-links.mjs` rewrites both to the site's base (`scripts/site.mjs`)
after the build, and `scripts/check-links.mjs` then fails the build on a missing page, heading or
file, or a path outside the site. A new page needs an entry in the sidebar in `astro.config.mjs`.
Everything in `docs/next/website` except `src/content/docs` and `src/data` is herdsman's own; herdr
keeps its website in a separate, private repository.

`src/styles/custom.css` holds the styles herdr's pages expect from herdr's site, such as the
`.mobile-doc-shots` block of phone pictures in `how-to-work.mdx`. Its two pictures,
`public/assets/mobile-*.jpeg`, are placeholders: herdr's would show herdr, and taking the block out
of herdr's page would conflict at merges. Replace them with phone screenshots of herdsman under the
same names.

The screenshots in `src/assets/screenshots/`, which the README shows too, come from
`just screenshots`. It builds a release binary and runs `scripts/screenshots/run`, which stages a demo
with made-up repositories and agent states in its own HOME, sockets and tmux session, and writes the
same images byte for byte while herdsman's look stays the same. Rerun it when the sidebar, panes,
stacks or menus change how they look, check the images, and commit them.

`package.json` overrides `postcss-selector-parser` to 7.1.6 inside `postcss-nested`, for
GHSA-rj75-hqrm-r3gf: Starlight's code blocks still pull in `postcss-nested` 6, which wants the
vulnerable 6.x, and the site builds byte for byte the same either way. Remove the override once
`npm ls postcss-nested` shows 7 or later without it.

## Repository settings

- **Rulesets.** "Long-lived branches" stops `main`, `dev` and `test` from being deleted or
  force-pushed, for everyone; the release flow only fast-forwards them. "Release tags" lets only
  repository admins create, move or delete `v*` tags, so nothing else can start a release. To get
  past either in an emergency, disable it under Settings → Rules, then turn it back on.
- **Dependabot** opens one grouped pull request a month each for GitHub Actions and the docs
  site's npm packages, into `dev`; review and merge them like any other. Rust dependencies are not
  in it: they arrive with each merged herdr release, so `Cargo.lock` stays herdr's and herdr's
  choices hold, such as holding back an update that breaks rendering. Dependabot alerts still
  report Rust advisories; a fix that cannot wait for herdr is a hand edit. The Actions updates
  touch herdr's workflows too: when a merge conflicts in one, take herdr's side.
- **Security reports** arrive through private vulnerability reporting, as `SECURITY.md` describes.
  Fix them in a private advisory fork or on a branch, ship the fix, then publish the advisory.
- **Test retries.** `.config/nextest.toml` retries a failing integration test in `tests/` once;
  nextest reports a test that passed on retry as FLAKY. Unit tests are never retried.
- **Community files**: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1),
  `SECURITY.md`, the issue forms and pull request template in `.github/`, and `CODEOWNERS`.

## Where herdsman lives

`upstream/rename` sets the repository, `remziduzagac/herdsman`, and the site,
`remziduzagac.github.io/herdsman` on GitHub Pages, for everything taken from herdr. The site serves
`latest.json`, the installers and the agent-detection catalog. Until a release publishes them,
`herdsman update` and remote installs find nothing to fetch.

To move herdsman elsewhere:

1. Set `SITE` and `OWNER` in `upstream/rename` and commit on `dev`.
2. Re-import the revision `herdr-import` already holds. The new commit changes only those values;
   merge it as in step 3.
3. Update herdsman's own files, which the rename never touches: `git grep -n remziduzagac`.
