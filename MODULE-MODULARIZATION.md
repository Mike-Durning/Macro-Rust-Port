# Module boundaries

Files are grouped by intent with a target below 200 lines. Shared contracts live
in core; Windows ownership lives in server; view state lives in ui. Avoid catch-all
helpers and single files mixing transport, persistence and rendering.

- Core: models, catalog, bindings/macros, lighting, profile rules, protocol.
- Server device: discovery/transport, reusable session, snapshots, control transactions
  and targeted lighting updates. Storage separates atomic profile/installed-state
  persistence from legacy name migration. Core profile_names owns shared name rules.
- Server runtime: registration, execution scheduling, OS input encoding.
- Server peripherals: exact Naga X discovery/session, typed transport, snapshot
  normalization, transactions and cached presence. Settings orchestration stays
  separate from wire framing and hardware tests. API tasks use a separate lock.
  Core naga/lighting owns the exact two-zone lighting selectors and packets.
  UI lighting/color, color_code and brightness are shared signal/callback fields;
  lighting/mod adapts keyboard HSV and devices/naga/lighting adapts mouse RGB.
  Parsing, clipboard behavior, decimal conversion and styles have one implementation.
  Peripheral lighting_tests isolates zone coverage/failure regressions and shares
  its simulated device with transaction_tests through test_device.
- Server API: host/origin policy, endpoints and HTTP error translation.
- Server profile_transfer: separate native STA pickers from bounded JSON/file naming;
  API transfer tasks never hold the USB service lock while waiting for user input.
- UI: compact workspace, physical board controls, orientation geometry/preferences,
  lighting, reusable inputs, profile transfer, shortcut editor, macro editor and a
  single macro-step view. State separates the pure apply queue, sync controller,
  device reads/polling, profile workflow and JSON transport.
  Sidebar separates device selection/automatic connection status, local width/collapse preferences
  and pointer/keyboard resizing from profile content. The app only composes the
  header-free workspace and polling; display changes never enter Model's apply queue.
  UI devices separates persisted selection/poll epochs from the Naga editor. Its
  draft, read/queue state, sync, photos/physical selection, settings and assignment
  editor each own a small file. Keyboard profiles/editor remain mounted while hidden.
  Mouse profile_actions owns local persistence/metadata, profile_application owns
  serialized explicit preset application, profiles composes the sidebar and
  profile_item owns row interactions. Shared typed presets live in core/naga/profiles;
  storage/mouse owns separate disk files and peripherals/profile_transaction owns
  the single preflight/readback transaction. connections owns native read-only recovery.
  Profile list items own their independent selection and inline rename/delete
  controls; state owns local metadata requests separately from the apply queue.
  The profile status_notice component pairs a compact badge with New below the
  heading and keeps full details underneath; the app has no second status banner.
- Styles: base layout, board geometry, lighting controls, assignment editor, profiles
  and responsive rules. Display rotation never changes firmware slot identities.
- Development: `tools/` owns watcher/service lifecycle; the feature-gated server
  `development/` module and `public/development.js` adapt watch events to browser updates.

Hot reload is the default UI development workflow and a priority for every
refactor. Keep new/moved Leptos modules, shared core inputs, styles/assets and
relevant build inputs within watch coverage. Preserve CSS state retention and
UI-only WASM rebuilds without native service restarts. Use `start.ps1` (or
`dev.ps1` for logs), save a source edit and verify it appears in the browser.
Update the development flow in ARCHITECTURE.md and affected AGENTS.md files when
watch inputs or rebuild/reload responsibilities change.

Update ARCHITECTURE.md and inherited module AGENTS.md when ownership/data flow
changes. Preserve board behavior when refactoring. Test boundaries and failure handling,
not a mirror of every private function. Build the actual native/WASM release,
start it, inspect the browser UI and verify the connected board read path.

