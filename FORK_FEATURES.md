# nonlog fork feature contract

This file is the authoritative checklist of behavior added by `nonlog/Recall` on
top of upstream Recall. These items are intentional product behavior, not
 temporary patches. Do not remove, replace, or silently revert them during an
 upstream merge/rebase unless the user explicitly asks for that specific change.

## Mandatory upstream-merge procedure

Before merging or rebasing a new upstream release:

1. Read this file before resolving conflicts.
2. Compare every feature below against the proposed merge tree. An upstream
   implementation may replace a fork implementation only when it preserves the
   same user-visible behavior and data-safety guarantees.
3. Keep the upstream adapter/runtime implementation when possible and re-apply
   fork behavior as small additive patches. Do not revive retired fork adapters
   just to avoid adapting to upstream.
4. Run `make check` before push, then exercise the local Windows smoke checks listed below.
5. Update this file in the same change whenever a retained fork
   feature is intentionally added, changed, or retired.
6. For commits created by an agent, author and committer must both be
   `Codex <codex@openai.com>`.

## Automated upstream-sync guard

- `.github/workflows/sync-upstream.yml` checks upstream main daily and on demand,
  merges it into a candidate commit, and automatically pushes that commit to
  fork main only after the fork contract and complete `make check` pass.
- The push uses a compare-and-swap lease against the checked-out main SHA, so a
  concurrent main update aborts the sync instead of overwriting it.
- Merge conflicts or validation failures leave fork main unchanged and create or
  refresh a needs-fork-review issue or recovery PR.
- scripts/check-fork-contract.sh is part of make check. A clean Git merge that
  removes a fork invariant therefore fails before an automatic main push.
- Automated merge commits use Codex <codex@openai.com> as both author and
  committer.
- Review and main-branch pushes use the dedicated
  `UPSTREAM_SYNC_DEPLOY_KEY_B64` SSH deploy key so upstream changes to
  `.github/workflows/*` can be represented without granting merged candidate
  code persistent `GITHUB_TOKEN` git credentials.
- Landmarks: .github/workflows/sync-upstream.yml,
  scripts/check-fork-contract.sh, FORK_MAINTENANCE.md.

## Retained fork features

- Recent session trees include spawn children loaded in the search worker; Settings presents a scrollable shortcut table.

### Safe session deletion

- `Ctrl+D` moves native session data and a complete Recall export to Recall Trash;
  `Ctrl+Shift+D` permanently deletes.
- CLI supports Trash, permanent, explicit `--index-only`, and `--dry-run`.
- TUI supports bulk selection and one confirmation for the selected set.
- Unsupported/unsafe native deletion must fail closed and require explicit
  index-only deletion rather than pretending native data was removed.
- Pi deletion re-resolves a stale indexed path by source id inside Pi's configured
  session roots. A unique validated match may be trashed; after a complete successful
  trusted-root scan whose indexed path belongs to a currently available root, zero matches
  mean native data is already absent and an explicitly confirmed delete removes the stale
  Recall index only. Multiple matches, unavailable roots, traversal/file-read errors, or
  other incomplete scans fail closed instead of guessing.
- Codex deletion validates and re-resolves rollout files (including compressed
  `.jsonl.zst` / `.jsonl.zstd` rollouts) only inside the configured
  Codex `sessions` / `archived_sessions` roots. A missing rollout becomes safe stale-index
  cleanup only when the trusted-root scan finds no match and `state_5.sqlite` also confirms
  the thread id is absent. If `codex delete --force` exits nonzero, Recall rechecks both
  native surfaces: an already-absent rollout is accepted, or a still-present unchanged
  validated rollout may be removed directly only when Codex's registry is already absent.
  Registry ambiguity, moved paths, duplicate rollouts, and incomplete scans fail closed. Legacy
  Codex rows with no stored `source_file_path` may still be classified as native-missing, but only
  when the source id is a valid UUID, at least one trusted Codex root is available and fully scanned,
  no rollout matches, and the native thread registry explicitly confirms the id is absent.
- Claude Code deletion resolves configured Claude roots (`CLAUDE_CONFIG_DIR`,
  `$XDG_CONFIG_HOME/claude-code`, `~/.claude`), removes the session transcript,
  any sibling per-session artifact directory (`projects/<project>/<uuid>`),
  subagent `.meta.json` sidecar, `sessions/<id>.json` live metadata, and
  matching `jobs/*/state.json` job directories while never touching project
  `memory` directories. When native files are already absent, stale-index
  deletion succeeds only when the indexed path has a trusted `projects` or
  `transcripts` shape inside an existing configured Claude root and a complete
  scan finds no remaining native artifacts.
- VS Code Copilot Chat deletion removes only exact session-id JSON/JSONL files from known
  `User/globalStorage/emptyWindowChatSessions` and `User/workspaceStorage/*/chatSessions`
  locations. Copilot CLI and Grok deletion re-resolve whole session directories inside their
  canonical per-user stores, and historical rows are treated as native-missing only when their
  recorded path has the expected source-id structure. Scan/read ambiguities remain fail closed.
- ZCode deletion operates on its native `cli/db/db.sqlite` session row. Trash mode first creates
  a verified SQLite snapshot under Recall Trash, enables foreign keys, removes unconstrained
  `input_history` rows, then deletes the target `session` so native cascades/SET NULL rules run.
  Permanent mode skips the backup. Other ZCode sessions are never selected by the delete query.
- Droid deletion searches only its configured `~/.factory/sessions` (or
  `DROID_SESSIONS_DIR`) root for a unique UUID-named JSONL transcript whose
  `session_start.id` matches the selected session. Include only its exact
  `.settings.json` and `.settings.json.bak` sidecars; never delete a project
  directory, global Factory settings, or `.favorites`. Ambiguity, malformed
  headers, symlinks and unsafe paths fail closed. Verified stale-index cleanup
  needs an indexed path in a trusted existing root, a complete scan and no
  orphan settings. Re-check the native path set inside the staged transaction.
  The operation is local-only, not a Factory cloud session deletion.
- Native-aware deletion stages the Recall index deletion inside an IMMEDIATE SQLite
  transaction before native data is touched. SQLite lock/constraint/vector cleanup
  failures therefore happen first; native failure rolls the staged index change back.
- Upstream `omp` remains the authoritative OMP adapter/source id; the fork only
  adds safe deletion/path handling around it.
- Landmarks: `src/session_delete.rs`, `src/session.rs`, `src/tui/app.rs`,
  `src/tui/delete_state.rs`, `src/tui/ui/popups.rs`.

### Persisted Windows Trash and database

- Windows Trash defaults beside `recall.exe` and may be overridden with
  `RECALL_TRASH_DIR`.
- Windows database defaults to `<recall.exe>/data/recall.db` and may be
  overridden with `RECALL_DB_PATH`.
- Scoop manifest must persist both `trash` and `data`, so upgrades do not lose
  deleted-session backups or the Recall index.
- Landmarks: `src/session_delete.rs`, `src/db/store.rs`, `nonlog/scoop-www`'s
  `bucket/recall.json`.

### Independent rx harness package

- Upstream extracted `rx` into `samzong/rx` after Recall 0.6.2. The Recall
  Windows release no longer contains `rx.exe`; its Scoop manifest must only
  create shims for binaries actually present in that archive.
- Preserve the previously bundled `rx`, `rxc`, `rxx`, `rxo`, `rxp`, `rxd`, and
  `rxk` commands through an independently versioned `www/rx` Scoop manifest.
- Recall's persisted `data` and `trash` directories must remain intact when
  migrating from the bundled rx installer to separate packages.
- Landmark: `nonlog/scoop-www`'s `bucket/rx.json` and `bucket/recall.json`.

### Database bloat protection

- `session_events.summary` is capped at 4096 characters at write time.
- Schema migration compacts existing oversized summaries without deleting
  transcript messages, usage events, file history, or session identity data.
- Landmarks: `src/db/event_store.rs`, `src/db/schema.rs`.

### Native session titles

Prompt fallback is a last resort. When the source stores a native/generated
session title, Recall must use it and metadata parser versions must be bumped
when title parsing changes so unchanged files backfill correctly.

- Codex: read `state_5.sqlite.threads.name` plus append-only
  `session_index.jsonl.thread_name`; latest session-index rename wins when the
  state DB lags. Existing indexed sessions refresh without requiring rollout
  content changes. Landmark: `src/adapters/codex.rs`.
- Claude Code: use explicit `custom-title` when present; otherwise use the
  latest `ai-title.aiTitle`. Explicit custom title always wins over AI title.
  Landmark: `src/adapters/claude_code.rs`.
- Pi: use the latest `session_info.name` as the native/generated title.
  Landmark: `src/adapters/pi.rs`.

### TUI source branding

- Keep per-source colors/icons with terminal-safe fallbacks.
- `RECALL_ICON_STYLE` remains the user fallback control.
- `OminiSymbols` (`U+E1A0`–`U+E1CA` agent logo mapping) is the default when an
  agent icon font (`OminiSymbols` or `CascadiaOmini`) is installed on the host;
  if missing, Recall auto-installs the bundled `fonts/OminiSymbols-Regular.ttf`
  into the user's personal font directory and degrades gracefully to `Plain`
  Unicode marks until the terminal restarts, preventing broken PUA glyphs or
  Windows 11 `Segoe Fluent Icons` collisions. Unmapped agents keep their
  Unicode fallback. `omini`/`herdr`, `nerd`/`nerd-font`, and `plain`/`unicode`
  remain explicit `RECALL_ICON_STYLE` overrides. Release archives bundle
  `OminiSymbols-Regular.ttf` and its `OFL-1.1 + MIT + CC0` licenses in `fonts/`.
- The bundled locally patched font maps Droid to U+E1BB, with text fallback
  `❋`; Nerd Font mode retains the robot mark.
- User-selected release builds are Windows x86_64 and Linux x86_64 only;
  do not reintroduce macOS build runners in either main or extension Releases.
- Do not render an `[unknown]` host badge when a session has no location
  metadata. Real host labels remain visible when location metadata exists.
- Landmarks: `src/tui/source_brand.rs`, `src/tui/ui/search.rs`, and their callers/tests.

### TUI subagent trees and source tabs

- Group spawn-linked sessions beneath their parent when both are in the current results; forks and orphaned results remain visible at the top level. Trees start collapsed; `Ctrl+E` toggles the selected parent.
- Pi sessions with a `subagent-...<UUID>` session name (optionally followed by a numeric suffix) and parent link are indexed as subagents with spawn links; ordinary Pi forks stay forks. The metadata parser version must advance when this classification changes.
- Show indexed-source tabs using the existing source filter, with mouse selection and `Alt+Left/Right` cycling. Preserve active-tab visibility on narrow terminals.
- Landmarks: `src/adapters/pi_session.rs`, `src/tui/app.rs`, `src/tui/layout.rs`, `src/tui/ui/search.rs`.

### Shortcut UX

- Keep the upstream bottom shortcut bar rather than a fork-only replacement.
- Match current upstream bindings: `Ctrl+S` starts Sync and `Ctrl+P` opens
  Settings. The Settings popup must contain the complete keyboard shortcut
  reference, including bulk selection, Trash, permanent delete, usage, viewer,
  and other supported modes.
- Without an explicit agent selection, enable only agents with indexed sessions once the index is non-empty; agents installed later remain disabled until enabled in Settings (`Ctrl+P`).
- Landmarks: `src/tui/app.rs`, `src/tui/ui/popups.rs`, `src/tui/ui/mod.rs` tests.

### Skill Audit discovery on Windows/multi-harness setups

- Scan shared `.agents`, Claude, Codex, Pi, Gemini, and OpenCode skill roots.
- Use robust Windows home discovery.
- Normalize Windows backslash paths when identifying `SKILL.md` and references
  activity from indexed events.
- Landmarks: `src/skill_audit.rs`, `src/db/skill_audit_store.rs`.

## Explicitly retired fork behavior

Do not reintroduce these merely because they exist in old commits:

- The old `Primary/Subagents/All` top-level TUI filter.
- The custom `oh-my-pi` adapter/source. Upstream `omp` is authoritative.

## Local Windows smoke checks after an upstream merge

At minimum, verify on the installed Windows build:

- `scoop info recall` points at the intended fork version.
- `current/data` and `current/trash` are Scoop-persisted junctions.
- `recall info` uses the persisted DB and does not recreate the legacy
  `%APPDATA%/recall/recall.db`.
- With `sync_window=all`, the Codex primary-session set is complete against
  the active user-visible native thread set from `state_5.sqlite` / `codex resume --all`.
- A Codex session with a native rename matches Codex metadata.
- A Claude Code session containing `ai-title` displays that title rather than
  `/effort`, `<local-command-stdout>`, or the first prompt.
- A Pi session containing `session_info.name` displays that name rather than
  the first prompt.
- `recall usage` Skill Audit discovers the expected shared/user skill set.
- `Ctrl+D` performs Trash semantics and stores a complete Recall export for
  restore. `Ctrl+Shift+D` is the explicit permanent path. CLI trash management
  supports listing, restoring, and clearing entries.
