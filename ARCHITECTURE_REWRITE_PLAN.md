# Duck Life 1 Codebase Rewrite Plan

Status: architecture plan, written before implementation changes.
Scope: reorganize the native Rust port for clear ownership and maintainability while preserving behavior from the decompiled ActionScript. This is a staged rewrite, not a speculative gameplay redesign. The original SWF remains unchanged and the decompilation under `reverse-engineering/export/` remains the behavioral reference.

## 1. Audit findings

- Production Rust is about 15,000 lines across 22 source files; `src/main.rs` alone is 4,097 lines. Its responsibilities include resource loading, audio, all Macroquad drawing, input mapping, scene construction, simulation dispatch, reward settlement, saving, and the platform loop.
- Domain modules already provide valuable seams and extensive tests: `game_flow`, `save_data`, `hub`, `training`, source-derived composition modules, and separate race models. Keep these behaviors and tests; do not replace them with a generic game framework.
- `game_flow.rs` mixes state transitions with stage-coordinate hitboxes, hover copy, and presentation layouts. `training.rs` groups three unrelated training simulations and many geometry/entity helpers. Race behavior and settlement are split across several course modules, with duplicated primitives that have already begun to diverge.
- `RaceSimulation` is a leaky facade: common `racers()` and `camera()` accessors panic for Natural World, and convenience tick methods construct temporary/default collision maps. Replace these with typed course-specific views or narrower capabilities when the API is reorganized.
- Save state is represented both as string-keyed numeric `SavedData` and public positional/numeric `RuntimeData`. Their boundary must retain the established `mydata.sav` keys, defaults, unlock timing, reset behavior, and source-compatible quirks.
- Current tests cover extensive mechanics and source-derived details, but some visible paths are not end-to-end verified. Existing docs identify incomplete scene parity, approximated contacts, audio gaps, and an unverified normal-route Natural World result path.
- Review flagged a high-priority correctness investigation: `NaturalWorldRace::tick_with_collisions` appears to process jump/finish before movement and terrain although its own source-trace comment lists water → energy → racers → camera → terrain → finish → jump. Do not reorder it during extraction. First build a source-grounded regression/trace and compare normal-route ActionScript behavior.

Baseline evidence before changes:
- `cargo test --all-targets`: passed all targets and test suites.
- `cargo build --release --all-targets`: passed.
- `cargo fmt --all -- --check`: passed (the combined command proceeded to Clippy).
- `cargo clippy --all-targets -- -D warnings`: not run; the installed stable toolchain lacks the Clippy component.
- The directory is not a Git repository; there is no Git history or diff safety net. Preserve files and changes carefully; do not assume a clean-tree checkpoint exists.

## 2. Design principles

1. OOP in Rust means cohesive objects with explicit ownership and behavior, built with structs/enums and composition—not inheritance-shaped hierarchies.
2. Keep deterministic game/domain logic independent of Macroquad, filesystem, and audio APIs. Platform concerns live behind adapters.
3. Preserve the 640×480 stage, 50 Hz fixed-step cadence, input semantics, callback ordering, save keys, source oddities, and collision coordinate transforms unless a behavior fix is independently justified and tested against the ActionScript.
4. Keep each distinct source timeline/course policy explicit. Share only operations proven equivalent; do not deduplicate different movement or callback sequences merely because they look similar.
5. Treat coordinate units/origins explicitly: SWF twips, stage pixels, world pixels, and cropped raster pixels must not be silently interchanged.
6. Prefer a sequence of small, behavior-preserving migrations. Maintain old public module paths or re-export types while tests and callers migrate.
7. An unresolved or approximate source path stays documented as a parity gap; passing unit tests alone is not proof of full game parity.

## 3. Target codebase structure

```text
src/
  main.rs                         # thin Macroquad entry point / platform bootstrap
  lib.rs                          # public domain API and compatibility re-exports
  app/
    mod.rs
    game_app.rs                   # owns application state and runs explicit phases
    input.rs                      # raw Macroquad input -> typed game commands
    update.rs                     # fixed-tick coordination and domain-event routing
    session.rs                    # active scene/session and result ownership
  domain/
    mod.rs
    progression.rs               # typed skills, currency, appearance, inventory, unlocks
    flow.rs                       # legal screen transitions and domain commands/events
    hub/                          # chick motion, feeding, food/projectile events
    training/
      mod.rs
      flying.rs                   # flight state, coins, transitions, settlement facts
      running.rs                  # run state, hazards, coins, fall completion
      swimming.rs                 # swim state, obstacle/coin and collision geometry
    race/
      mod.rs
      model.rs                    # common identity/value primitives only
      geometry.rs                 # rectangles, affine transforms and alpha masks
      camera.rs                   # shared math; course-specific bounds/projection retained
      finish.rs                   # ordered, idempotent finish observations
      results.rs                  # result copy and award descriptions
      courses/                    # source-ordered course behavior and layouts
        beginner.rs               # Green Valley / Rocky / Lake / Natural World policies
        amateur.rs
        expert.rs
        world_championship.rs
  platform/
    mod.rs
    macroquad.rs                  # window, textures, rendering, input/time/audio wiring
    assets.rs                     # validated paths/loaders and domain asset bundles
    audio.rs                      # playback adapter and music policy application
    save_store.rs                 # filesystem implementation for native save repository
  presentation/
    mod.rs
    hitboxes.rs                   # measured 640x480 hit regions
    layouts.rs                    # source frame/layout metadata
    copy.rs                       # hover text and display strings, distinct from rules
  render/
    mod.rs
    hub.rs
    training/{flying.rs,running.rs,swimming.rs}
    race/{beginner.rs,amateur.rs,expert.rs,world_championship.rs}
    ui.rs                         # Macroquad drawing helpers and dynamic text
```

Migration note: this is the intended destination, not a one-shot directory move. Preserve existing source files as modules until each segment is migrated and verified. `src/main.rs` stays buildable at each step. `src/bin/ruffle_reference.rs`, assets, exported ActionScript, and reference evidence remain separate from production domain code.

## 4. Ownership and interfaces

- `GameApp` owns a `GameSession`, runtime progression snapshot, persistence adapter, options, audio adapter, and rendering resources. It coordinates `handle_input`, `update_fixed_tick`, and `render` explicitly.
- `GameSession` owns exactly the active training/race/championship state and any results needed for the current screen. Replace the parallel collections of unrelated `Option` fields incrementally with enums; do not discard source state when switching screens unless the current source flow does so.
- Training and race simulation objects own their own mutable state. Their ticks accept explicit inputs/collision observations and return events/outcomes; they do not call Macroquad or write files.
- Progression owns skill gains, shopping, unlocks, and one-time award rules. Persistence translates progression to/from established SharedObject-compatible keys and applies the correct flush policy.
- Presentation maps input coordinates to commands and maps domain results to source text/layout. It does not mutate the game.
- Renderers receive immutable model snapshots and a narrow asset bundle. Pure composition planners remain platform-independent; Macroquad performs texture loading and drawing only at the boundary.
- Use traits at actual seams (`SaveRepository`, possibly `AudioOutput`/`Renderer` for app tests), not as a blanket abstraction around every struct.
- A shared `RacerCore` is optional and limited to proven common fields/math. Keep course-specific modes, movement, callback phase order, finish rules, sensor handling, and camera transforms in course-owned policy/handlers.

## 5. Compatibility and testing gates

- Preserve all existing passing tests and their source citations. Keep the current test suite as the first regression gate for every migration.
- Add behavior tests before changing a bug or public behavior. A suspected bug must have a failing test tied to ActionScript evidence or a normal-route Ruffle trace before fixing.
- For application extraction, add tests around input → state transition → active session ownership → completion → result → save/reload. Test one representative path per subsystem, then add course-specific edge cases.
- Protect exact source order where it is measured: tick phase ordering, which racers are updated before finish checks, same-frame `gotoAndPlay` effects, countdown frame 150, save flush timing, and `Math.round`/numeric equality quirks.
- Protect store compatibility: the 22 source fields, string keys, defaults, missing/malformed-file behavior, exact award-once behavior, immediate unlock flush vs delayed wallet autosave, and settings/reset scope.
- Keep existing pure composition tests. Add renderer draw-plan tests before moving renderer logic; use actual native/Xvfb screenshots for changes to compositing, registration points, or dynamic screen output.
- After each phase run `cargo fmt --all -- --check`, `cargo test --all-targets`, and `cargo build --release --all-targets`. Install/enable Clippy only if available and safe; do not count its missing component as a code failure.
- Before claiming completion, smoke-test the native executable in an isolated save profile and verify a representative menu, training, race, settings/save path. Record remaining unverified ActionScript parity paths.

## 6. Staged implementation sequence

### Phase 0 — baseline and evidence ledger
- Keep the successful baseline results above.
- Add an ActionScript evidence ledger for the paths being changed: AS file/frame, callback/handler order, input/state conditions, resulting writes, save effects, and evidence confidence.
- Resolve Natural World callback order separately with a focused source trace/test. Do not bundle that behavior decision into structural cleanup.

### Phase 1 — isolate platform resources and rendering
- Move asset path/loading, `NativeArt`, Macroquad drawing helpers, and `NativeAudio` out of the main entry file into platform/render modules.
- Replace the monolithic asset container gradually with `HubAssets`, `TrainingAssets`, `RaceAssets`, and `UiAssets`; keep one aggregate owner during migration.
- Keep all asset IDs, filters, crop compensation, draw order, and source compositions unchanged. Add tests for frame selection and layer order where extraction creates a new seam.

### Phase 2 — establish explicit application/session ownership
- Extract `GameApp` state and separate input processing, fixed-tick update, and render dispatch. Keep exact call order from the current loop while moving it.
- Replace groups of per-scene `Option` values with typed `ActiveSession` and `ResultState` where ownership is clear; keep specialty championship lifecycle explicit.
- Add integrated tests for transitions and settlement to ensure one completion applies rewards once and display results retain their source data.

### Phase 3 — separate UI mapping from flow
- Keep the screen/action state machine in flow.
- Move 640×480 hitboxes, hover copy, shop/settings layout, and result text/layout into presentation modules.
- Preserve `GameScreen::timeline_frame` references and the measured hitbox regression tests.

### Phase 4 — establish progression and persistence boundary
- Introduce typed progression values and operations while preserving `RuntimeData` compatibility during migration.
- Add a save repository around `SavedData`; isolate legacy key names, serialization, flush timing, startup loader quirks, and reset behavior there.
- Migrate one settlement path at a time (training, Beginner, Amateur, Expert, Championship) with idempotence and save reload tests. Do not normalize source quirks by accident.

### Phase 5 — split large domain modules without behavior changes
- Split `training.rs` into training-mode modules and shared geometry. Keep entities and callback order alongside their owning mode.
- Reorganize race modules into shared proven primitives and clearly course-specific implementations. First factor pure geometry/finish/camera helpers; migrate courses one at a time.
- Replace panic-prone facade APIs with typed course access. Preserve public compatibility re-exports until downstream tests are migrated.
- Make the Natural World order correction only if its independent source-based RED/GREEN regression establishes the correct source order.

### Phase 6 — whole-project validation and parity record
- Run format, every target test, release build, and native smoke checks with an isolated save.
- Verify save/reload/reset, unlock flags, wallet rewards, training retry/continue, race results, and clean launch/exit.
- Update README and parity-gap notes with what was truly exercised. Do not claim identity or completion for untested rendering, audio, collision, or normal-route paths.

## 7. Immediate next implementation slice

After this plan is recorded and reviewed against the independent module audits, start with a low-risk structural extraction from `src/main.rs`: isolate asset path/loading and audio/render resources, retaining the current main-loop ordering and public domain APIs. This makes the highest-coupling boundary smaller before changing simulation behavior. Do not begin broad race deduplication or progression redesign in the same patch.

### Completed slice — training session ownership
- Replaced `Option<ActiveTraining>` plus three parallel `last_*_outcome` values with `Option<TrainingSession>` variants `Active(ActiveTraining)` and `Results(TrainingResult::{Flying,Running,Swimming})`.
- Kept `GameFlow` as the authoritative screen/timeline state. Results remain owned by the training session across the result screen and retry instructions; retry still follows instruction → begin → active.
- Fixed-tick order, input processing, settlement, audio effects, renderer selection, and timeline fallbacks remain unchanged.
- Focused and full suites passed. A native smoke completed a Flying round, showed the result screen, persisted fly-level/coin updates, and verified Retry returns to the Flying instruction screen.

### Completed slice — mutually exclusive active race scenes
- Replaced the parallel Beginner, Amateur, and Expert active-scene options with `Option<ActiveRaceSession>` variants `Course`, `Amateur`, and `Expert`; result views and World Championship flow remain separate.
- Reconciliation now uses one `GameScreen` match and a session-to-screen check. Existing course constructors, three-random-value consumption order, fixed-tick dispatch order, contact generation, Expert exit-before-finish check, settlement, and timeline fallbacks are unchanged.
- Three focused tests cover session/screen compatibility for each variant. Full suite/build and a native Green Valley race-entry smoke passed.

### Completed slice — race result ownership
- Replaced the three separate last-result options with typed `RaceSession` variants: active Course/Amateur/Expert simulations and their corresponding result views.
- Session-to-screen matching now retains only the result variant for its matching results screen; absent or mismatched state still falls back to the source timeline.
- Championship remains separate; fixed-tick and settlement ordering, immediate flushes, and Expert exit-before-finish ordering are unchanged.
- A result-screen matching regression, all-target suite, release build, and Green Valley race-entry smoke passed.

### Completed slice — Championship session ownership
- Added `ChampionshipSession` to own `WorldChampionshipFlow` and its camera position, keeping the championship's gate/race/results/game-finished/crown/timeout lifecycle separate from standard races.
- Removed the duplicate `last_championship_result`; the renderer reads the result retained by the flow. This preserves the result data through the source transitions without a second mutable cache.
- Routed both input-driven and app-reconciled race entry through the session so a successful entry resets the camera to its source start position. The camera's one-eighth tracking and clamping are unchanged.
- Added a test proving successful entry resets an offset camera. Verified exported root button `DefineButton2_758` calls `gotoAndStop(52)`; frame 52 initializes the race, frame 53 selects result copy, frame 54 checks `_root.hat5`, and frame 55 writes/flushes the crown unlock.
- Focused session test, formatting, `cargo test --all-targets`, and `cargo build --release --all-targets` passed. An isolated Xvfb run navigated Play → Skip → Farm Hub → Race Central → Championship gate → start; the captured frame showed the World Championship countdown, and the prepared save retained its unlock fields.

### Completed slice — Flying transition ownership
- Moved the pending flying start transition into `TrainingSession::StartingFlying` and removed the separate `flying_start_transition` option from app/input coordination.
- Preserved the source order: button `DefineButton2_569` seeks frame 40; `DefineSprite_468/frame_40/DoAction.as` invokes `_root.nextFrame()`. App still advances the transition on fixed 50 Hz ticks and switches to active flight only after frame 40.
- Kept Back/Escape cleanup, retry, and instruction-timeline fallback behavior; transition rendering now reads the session-owned frame.
- The new session-frame regression failed first because the session API was missing, then passed after implementation. Existing source-frame transition tests, format check, all-target suite, and release build passed.
- Xvfb smoke captured the transition and active flight, then used Right to finish; the Flying results screen appeared, Space returned to instructions, and the isolated save read back `money=2` after the collected coins were settled.

### Completed slice — Farm Hub timeline-session lifecycle
- Added `FarmHubSession` to own hub feeding actors and their input/tick view. `RuntimeData` remains app-owned and persistent across screen transitions.
- Reset the session when `GameScreen::FarmHub` is re-entered, matching root frame-9 clip re-instantiation. Source `onClipEvent(load)` handlers reinitialize food drag/velocity and chick movement; corresponding actors no longer carry stale transient state across shop/race/training screens.
- Kept the existing tick/random sequence unchanged: the same random-gate check precedes the same `HubFeeding::tick_with_random`, which preserves chick/eating processing before the seed and skill-seed callbacks.
- A test-first lifecycle regression failed on the missing `FarmHubSession`, then passed after implementation. Hub-feeding tests, format check, all-target tests, and release build passed.
- Isolated Xvfb smoke exercised Play → Skip → Farm Hub → feed → Shop → Back → Farm Hub. The hub rendered on return, and the save read back `seed=4` and `stalvl=6`, confirming feeding counts and progression survived the transient session reset.

### Completed slice — exclusive interactive-session ownership
- Replaced the separate top-level training and ordinary-race options with `Option<InteractiveSession::{Training, Race}>`. Championship remains separately owned because its gate-to-crown flow spans additional root timeline screens; Farm Hub remains a distinct timeline session.
- `InteractiveSession::matches_screen` delegates exact event/result identity to `RaceSession` and validates training variants against the screen kind. Flying start remains on Flying instructions; training results persist through matching retry instructions; nonmatching and noninteractive screens clear the owner.
- Input, fixed update, settlement, and rendering now access the appropriate typed variant through narrow accessors. Fixed-tick sequence, three-value race RNG consumption, collision ordering, award/flush timing, Expert exit-before-finish, and timeline fallbacks remain unchanged.
- Test-first regressions verified Flying-start and Flying-result/retry screen compatibility; existing per-race session matching tests remain. Formatting, targeted training/race tests, all-target suite, and release build passed.
- Isolated Xvfb smokes exercised Flying transition → active → results → retry and entered the Green Valley countdown after consolidation; the training save read back the settled coin value.

### Completed slice — panic-free race facade capabilities
- Changed the deprecated `RaceSimulation::racers()` and `camera()` capabilities to return `Option`, removing their panic paths for Natural World while preserving `standard_view()` as the primary combined capability.
- Verified the exact contract with a RED/GREEN test: Natural World returns `None` for both; Green Valley returns `Some`. No production caller depended on the old signatures; course-specific simulation and callback order are unchanged.
- Formatting, all-target tests, release build, and an isolated Xvfb Green Valley countdown smoke passed.

## 8. Progress log

- Architecture audit complete: production Rust modules and representative root/course ActionScript handlers were reviewed; three independent read-only reviews covered the app/rendering, flow/persistence/training, and race domains.
- Structural extraction started: Macroquad audio now lives in `src/platform/audio.rs`; asset/save path policy lives in `src/platform/paths.rs`; exported asset loaders live in `src/platform/assets.rs`; lifecycle/update coordination lives in `src/app.rs`; input dispatch lives in `src/app/input.rs`; rendering is split across `src/render/{mod,race,hub,training}.rs`; the thin Macroquad entry point delegates to `app::run()`.
- Persistence writes now pass through `FileSaveRepository` in `src/platform/save_store.rs`; the existing `SavedData` format remains unchanged. Missing-file defaults and a save/load round trip have focused unit tests.
- `src/main.rs` is now a 141-line Macroquad bootstrap/test entry point. Race active scenes/results use typed `RaceSession` variants in `src/app/race_session.rs`, grouped with training as the exclusive `InteractiveSession`; Championship flow/camera remains in `ChampionshipSession`; training start/active/result state is in `src/app/training_session.rs`; Farm Hub timeline actors are in `FarmHubSession` and reset on frame-9 entry. Settlement/contact mapping lives in `src/app/race_settlement.rs`; input dispatch is in `src/app/input.rs`; `src/app.rs` owns lifecycle and fixed-tick/update coordination. Renderer responsibilities are split by screen family, though `NativeArt` remains broad; presentation mapping remains isolated in `src/presentation.rs`.
- Race settlement and input extraction preserved award timing, unlock flushing, sensor mapping, input-to-action ordering, and the existing regression tests; no gameplay behavior was intentionally changed.
- `src/training.rs` is decomposed into `src/training/{flying,running,swimming}.rs`, preserving the `training::` API via compatibility re-exports and preserving each mode's logic/tests.
- Race facade exposes `standard_view()` for standard four-racer courses and `natural_world()` for its distinct racer/camera types. Deprecated `racers()`/`camera()` compatibility methods now return `Option` instead of panicking; RED/GREEN tests cover both Natural World absence and standard-course presence.
- Latest verification after panic-free race capabilities: `cargo fmt --all -- --check`, `cargo test --all-targets`, and `cargo build --release --all-targets` passed. The isolated Green Valley countdown smoke passed; prior Xvfb smokes reached Flying transition/active/results/retry, the Championship gate/countdown, and Farm Hub feeding/re-entry. Clippy remains unavailable in the installed toolchain.
- Remaining parity/architecture gaps: `NativeArt` remains a broad resource bundle; `app.rs` still contains sizeable scene/session orchestration; audio parity is partial (race audio unimplemented); some collision/render paths still rely on approximations; interactive race/training/settings/save-reset paths have not all been smoke-tested end-to-end. This rewrite remains in progress.

