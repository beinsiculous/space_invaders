# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo run                     # play the game
cargo run --features editor   # run the game inside the engine's scene editor
cargo build                   # compile check
cargo test                    # run the headless suite (see "Tests" below)
cargo test <test_name>        # run a single test
cargo clippy --all-targets -- -D warnings   # must stay clean
```

The game depends on the `insiculous_2d` engine by relative path (`../../insiculous_2d`); both checkouts must sit side by side or nothing builds. Engine crates used: `engine_core` (always) and `editor_integration` (only behind the `editor` feature). The `deion_assets` symlink at the repo root (`-> ../../deion_assets`) makes the same assumption.

## Architecture

The player markers use the engine's `game_ui_camera` and `players_menu::markers`.
Publish the matching engine first. The verified engine revision is `21df3be`.
Use the world projection for the lids and the screen layout for the score band.

This is a single-crate game (`insiculous_space_invaders`), shipped as **Toast Busters** — Space Invaders re-skinned into the Deion world. `SpaceInvadersGame` (in `src/types.rs`) implements the engine's `Game` trait in `src/lib.rs` — `init()` loads the sheets and spawns the countertop, which stays up under the menus; achievements register in `register_achievements()`, which the engine calls before the window opens; `cargo run -- --achievements-manifest <path>` exports the list; the cannons, the fleet and the bunkers spawn fresh in `start_game()` (`gameplay/flow.rs`) once the menus pick a mode. `main.rs` and `web_entry.rs` are thin entry points. With `--features editor` the identical game runs inside the engine's scene editor via `editor_integration::run_game_with_editor`, and at `/playground/toast-busters/` in the browser (the same feature, built by the engine's `build_wasm.sh --kind editor` and served from the site); no game code changes between the modes. The bare native window is fixed at 800×600 (`main.rs`): the game world is authored for that size. The HUD lays out its score and life icons together inside the visible game area.

**State machine drives everything.** `GameState` (types.rs) is matched at the top of `update()`: `TitleScreen`/`ModeSelect`/`Achievements` dispatch to handlers in `menu.rs`; `LevelCard` dispatches to `level_card.rs`; `Playing` and `GameOver { won }` fall through to `update_gameplay()` in `gameplay/mod.rs`, which orchestrates the per-frame steps implemented across `gameplay/{boss,players,combat,bunkers,flyers,formation,pals,saved,flow}.rs`. Flow is Title → Mode select (1P / 2P co-op) → Chaos select → seven stages (`LevelCard` → `Playing` across White Bread, Rye, Bagels, Sourdough, Toaster Pastries, French Toast, and the Stay Pufft giant croissant finale) → GameOver (Space restarts, Esc to title).

**Module layout:**

- `wardrobe.rs` — loads pairs of matched bodies, the spread's jet and its colour (four spreads, five lids counting bare glass) into the shared `Wardrobe<Jar>`. The hit spray travels outwards from the glass so the face and lid stay visible. **A jar and what is on his mouth are separate sheets**: eight bodies (spread × role) and ten pieces of gear (`ai_jar_<gear>_<role>_3d`), the engine's `WornSprite`. The heap of jelly on an open jar is gear too, so a jar always wears something. Gear is drawn in strawberry and dyed with `Spread::jelly` as it loads (`load_dyed_sheet`), so a new spread needs no new gear art. `GEAR_CELLS` and those colours are the bake's as well, in `sculpt_jar.py`, and `art_tests.rs` holds them to the sheets. Equip changes live and detached hurt textures and gear in place. Keep the gameplay role independent of saved outfits.
- `art.rs` — one `SheetSpec` per synced sheet (path, cell, and the opaque box **measured** from the PNG over the frames the subject plays), the clip names the game types, one draw depth per sheet, the burst colours, the `Spread`s, the `Toasted` roster table (`ToastedSpec`: sheet, depth, points, hits) and the `Hero` table (wide and narrow jars, sheet, shot, muzzle, life icon)
- `constants.rs` — the layout (the HUD band's rows, the flyby lane, the rows' and columns' cell centres, the bunkers, the ground) and all tuning (speeds, rates, caps, the bunker damage thresholds and the measured slice table, timers), plus the derived positions (`column_cell_x`, `cannon_y`, `cannon_max_x`, `cannon_spawn_x`)
- `types.rs` — game state: `PlayerState` (hero, the game's own x, facing, shots, lives, streak, clog and respawn timers), `Invader`, `EnemyShot`, `Flyer`, `Notice`, `Bunker`/`BunkerState`/`BunkerBlock`, `Sheets`
- `spawning.rs` — every entity recipe and the clip machines; `hud.rs` — the HUD band's map in board space
- `levels.rs` — the seven-level progression (`LEVELS`), chaos-tier runtime toast shading (`toast_shade`), and Poptergeist's alternating pop-up bounce (`bounce_vertical_step`)
- `level_card.rs` — inter-level cards with § 5 flavor taglines, chaos-tinted previews, screen-reader announcements, and Stay Pufft's boss health bar
- `gameplay/` — `mod.rs` (frame orchestration, boss pipeline isolation, pause gate, F1 overlay, visibility), `boss.rs` (Stay Pufft patrol, hover, hit flash, multi-crumb spread attacks), `formation.rs` (march, Poptergeist pop-up, body-edge landing, bunker chomp), `combat.rs` (Toasted fire, Bagelgeist's hole, multi-hit damage, sole-owner win/progression check), `bunkers.rs`, `flyers.rs`, `pals.rs` (the butter stick and the butterknife), `saved.rs` (the happy toasts and sandwiches on their way out), `players.rs`, `flow.rs` (wave cleanup, level transitions, match lifecycle)
- `drawing.rs` — all UI; `menu.rs` — menu input; `effects.rs` — particle presets; `achievements.rs`
- `music.rs` — RU-D2: the eleven bindings, the moments that trigger them, the game's counts and the fleet's bob, over the engine's `GameMusic` (§ Music below)

**Formation march is an offset, not per-entity AI.** Each `Invader` keeps its fixed `(row, column)` slot; `spawning::invader_home` is where its body stands before any march (the slot's whole-pixel cell centre, minus the sheet's measured offset). The whole fleet shares one `formation_offset` + `march_dir`. Pure `march_step()` bounces the offset off `MARCH_BOUND_X` using the outermost **live** columns' cell centres (dead columns widen the march span) and reports `descended`; each bounce drops the offset by `DESCEND_STEP` (16). `march_speed()` ramps linearly from `MARCH_SPEED_BASE` to `MARCH_SPEED_MAX`. **The landing reads body edges**: the fleet lands when a live Toasted's bottom edge reaches `INVASION_Y` (−236, the top of the wide jar's envelope), the only landing rule — it lies above every cannon.

**Collision is hybrid — rapier events where they exist, manual AABB where they can't.** Shots are dynamic sensors (gravity 0, a `Lifetime` safety net); the Toasted, the cannons and the flyers are kinematic; bunker blocks are static sensors. Collision events are drained ONCE per frame and shared. Rapier does not report kinematic-vs-static pairs, so `rects_overlap()` covers the fleet chomping bunker blocks; the shot–shot cancel inflates its AABB by half a frame of closing speed. **A player's shot collides as its 2 px centre line** over its drawn height, narrower than the jet it draws — classic Invaders' thin shot.

**Bagelgeist's hole is decided at first contact.** `combat::filter_passing_contacts` runs on the drained events before anything resolves a hit: a player's shot whose *started* contact with a Bagelgeist finds its centre line inside the ring's hole (`BAGELGEIST_HOLE_COLUMNS`, x 28–35 of the cell, clear in every `march` frame however he sways) becomes a passing pair; every contact of that pair is dropped until the two part (a `stopped` event) or either goes. A fixed gap would slide sideways under a fast shot crossing a moving bagel; deciding once keeps the hole a hole, needs no compound collider, and lets the shot go on to whatever is above.

**The cannons are jelly jars.** Each collides as its **envelope** — the `idle`, `walk` and `fire` union of every look in the wardrobe (wide 46×54, narrow 34×47) — and stands on `GROUND_Y` (−290); the position is the envelope's centre. It faces the way it last moved: a negative x-scale, the sprite offset's x negated with it (the engine turns an offset but never scales it), the muzzle's x mirrored; the collider never turns. `fire` plays out — movement never cuts it short. **A lost life plays `hurt` as a detached one-shot** at the cannon's spot and facing: on a surviving hit the cannon is hidden and inert for 0.4 s, then reappears at its spawn — authoritatively, the body reset and the game's own `PlayerState.x` set, since movement reads that x, never the transform; on the last life the hurt holds its final frame (kept in `transient_visuals`) until a restart or a quit, and the cannon goes.

**Butter bunkers are blocks with a damage count.** Each bunker is 4×3 blocks of 16 px slicing its 64×48 art; a block spawns only where its `intact` slice draws at least 16 opaque pixels (ten a bunker). Every destruction goes through `damage_bunker`: the state comes from the damage (`intact` 0–1, `damaged` 2–3, `critical` 4–5, `melted` 6+); on a state change every block whose slice of the new state draws too little melts away without adding damage, and every block left draws its slice of the new state (`spawning::block_tex_region`, the cell read from the state's sidecar clip). `melted` keeps only the bottom row, so it shows when a bunker is eaten from above; one shot out from below is carved away as it melts.

**A spread saves a Toasted; nothing dies.** The hit that finishes one takes its body out of the fleet at once and leaves a happy toast in its place (`gameplay/saved.rs`): no collider, no shots, no count toward the landing or the win. He wears the `Spread` component his shot left the jar with, so changing jars mid-flight changes nothing, and loses the chaos shade. He plays `saved_<spread>`, dances `happy_<spread>` in his slot of the march (`SAVED_STAYS_SECONDS`), behind the live slices, turning back at the sides when the fleet goes past them, then pops up and fades out below the HUD band. **The last one is seen:** when nobody is left to save the wave is won at once (the shots and the flyer go, the clear chord plays, and at the finale the scores and achievements are saved, so quitting mid-dance keeps them), but `wave_over_in` holds the next level card or the win for `WAVE_OVER_SECONDS`, his dance and most of his pop, and no jar fires meanwhile. Stay Pufft dances where he stopped. The code still says *bust* for the music's bindings and the shot outcomes.

**Two of one bread saved together make a sandwich.** A toast saved within `SANDWICH_SECONDS` and `SANDWICH_REACH` of the nearest unpaired one of his bread pairs with him at once: each pays the player who saved him a second time, then the two slide to `SANDWICH_APART` either side of their middle while they change and are replaced by one sandwich, which claps together (`join_<left>_<right>`), dances and pops like a toast. The sheets name a pair of spreads in `Spread::ALL`'s order, so that order decides who goes left. When the last save of a level makes a pair, `wave_over_in` waits for it too. Every level is one bread, so only that bread's sandwich sheet is loaded, behind the level card, and the last one unloaded (`load_sandwich`): a sheet is 15 MB of texture. The Ala-Moan and Stay Pufft make none.

**The butter pals come once a level** (`gameplay/pals.rs`), the first time a bunker reaches `critical`: two allies nobody steers and nothing touches, sprites with no body. The butter stick walks in from that bunker's side, gives it back one state with each round of his `patch` clip (`patch_bunker`: every block that state draws stands again) until it is whole or he has given three, and walks off. The butterknife guards for the rest of the level: he goes for the nearest Toasted whose feet are within `KNIFE_WATCH_HEIGHT` of the bunkers' tops, lunges, and leaps or stoops, so his tip is in it on the clip's frame 8, and rests 4 s. His swipe is one `Hit` through `strike_invader`, as a jar's is, in `Spread::Butter`, with no player: no score, no streak, and a sandwich he half makes pays only the other half. They cheer a level won (he finishes a swipe first), stand by one lost, and go with the wave.

**The flyby lane** holds one flyer at a time; each spawn roll sends Maxwell's cake saucer three times in four and The Ala-Moan once (`flyer_kind_for`). The saucer pays its mystery bonus and earns Saucer Hunter (`ufo_hunter`). The Ala-Moan leans the way he flies and shakes dry crumbs down every 1.2 s over the field: dry crumbs clog a live jar for 1.5 s (no shot, no life lost) and pass the Toasted. A shot saves him where he is, for 100. Both count as kills for the streak. The flash or clog notice shows in the HUD band's one transient slot, the newer replacing the older.

**2P co-op conventions:** everything in `gameplay/players.rs` is parameterized by player index so 1P and co-op share one code path. The solo cannon answers to BOTH input slots (mouse takeover is 1P-only); co-op puts P1 at −120 on player 1 and P2 at +120 on player 2. Per-cannon shot caps are independent (`volley_fits`); a cannon at 0 lives despawns while the survivor plays on — `coop_defeated` ends the match only when every cannon is out. Gameplay reads `ctx.players`, never raw keycodes (F1 debug toggle is the sanctioned exception).

**Editor naming:** every spawned entity gets a `Name` component ("Sour-Doom r0 c3", "Bunker 2 r1 c3", "Jet", "Maxwell's Saucer", "Wide", "Countertop") — keep this when adding entities.

**Coordinate and scale conventions (the main trap):**
- World origin is screen centre; the window is 800×600 (`WIN_W`/`WIN_H`).
- One art pixel per window pixel: a sprite's scale is `SheetSpec::scale()` (its cell over `RENDER_UNIT` = 80), pixel-snapped (`with_pixel_snap(true)`). Positions are chosen so every cell centre is a whole pixel (`SheetSpec::position_for_cell`); a body centre, and so a collider's, may sit on a half pixel. Never scale a sprite to fake a footprint — re-measure the art.
- Collider shapes use **absolute pixels** and IGNORE `Transform2D.scale`. Colliders are sized from the same measured boxes the sprites are anchored by. `F1` in-game (or `C` in the editor) overlays magenta collider outlines.

**Chaos modes** (engine `ChaosMode`) split the fleet buffs deliberately — `player_fire_caps()` in gameplay/combat.rs is the SSOT for the player's answer, `(shots_per_fire, max_live_shots)`: **Normal** one shot in flight; **Insane** the fleet marches 1.8× faster, four single shots with rapid regrowth. **Ridiculous** speeds enemy fire 2.4× and gives each jar a five-jet fan (`HeroSpec::fan`, measured from his own `fire_shotgun`). **Insiculous** combines both buffs and allows three volleys per jar. **Both jars fire the same shots** (Jesse, 2026-12-26); only where they leave the glass differs. Each special plays one cycle per accepted shot, over the poses `RAPID_POSES` and `SPREAD_POSES` name, which show no jelly that has left the jar, so only the live shots draw the flight. Each fan chips at most two butter blocks and resets the streak only when every jet misses. The regression test `fleet_buffs_split_across_chaos_modes` pins the split. The chaos theme is the accent layer only — the banner, the menus, the particle counts; no art is tinted by it, and the golden toast draws as drawn in every mode.

**Achievements** (achievements.rs): 11 — clear + perfect (no life lost by ANY cannon) per chaos mode, Sharpshooter (10 saves in a row; a miss or a cancel before scoring resets the streak, a Sour-Doom's absorbed hit neither counts nor resets it), Last Slice (win with some cannon on its last life), Saucer Hunter. **The ids, the score keys and the save paths are the game's original ones** and stay; the titles and descriptions are Toast Busters'. Persist to `saves/space_invaders_achievements.json`.

**Visuals:** every gameplay sprite is synced art, drawn white with emissive 0. **One draw depth per sheet** (`art.rs`), nested countertop, bunkers, dry crumbs and saved toasts (both behind the formation), the Toasted, the saucer, the butter pals, The Ala-Moan, wide and narrow jars, the shots, the bursts and splashes. A saved toast is the one exception, sharing his kind's sheet at a depth behind it: the shader discards clear texels, so opaque art split that way punches no holes. **No lattice draws** — the countertop's grout is the grid, and the engine's `GridBackdrop` over it read as two grids (Jesse, 2026-10-13); kills and hits keep their drawn bursts and particles. Every one-shot — ice bursts, butter splashes, the cannons' hurts — is kept in `transient_visuals` so a restart or a quit ends it. Particle presets live in `effects.rs`. Life icons use the matching tag on the life sheet. The HUD draws one per remaining life during a match. Players uses localized engine controls and jar labels with English fallbacks.

**Tests** are fully headless:
- `src/flow_tests/wardrobe.rs` checks mid-volley gear changes, both hurt paths, respawn, remote takeover and return, score and achievement preservation, and identical input traces with and without gear.
- `src/gameplay_tests.rs` — the march and its pacing (8 descents to the bunkers, 13 to the landing), the body-edge landing, the roster, caps and the fleet-buff split, the thin shot, the hole's columns, the cannons' spawn and ground, the bunker states and the two chip sequences, the flyby roll and lane, and physics over the exact recipes (a shot reaching a Toasted, the flyer and a block; burnt and dry crumbs reaching a cannon; `Lifetime` expiry)
- `src/art_tests.rs` — every measured number re-measured from the synced PNGs: every box is the union of the frames its subject plays, the envelopes hold all forty jars, the muzzles and the shotgun's five drops sit on the drawn jelly in every jar, the hole, the bunker slice table; every clip the game types is in its sidecar and every one-shot plays once; the depth ladder
- `src/flow_tests.rs` and `src/combat_tests.rs` — the match through the engine's `GameHarness`: facing, muzzle and body in both facings, each jar's fan, rapid reload and `fire` playing out, the three hurt paths, the life icons, every HUD string in its box in the real font, restart and quit leaving nothing; the hole at the fastest march both ways with both shots and a hole shot going on to strike the Sour-Doom above, a ring shot busting the bagel, Sour-Doom's absorbed hit keeping the streak, a bunker chipped from below and redrawn, dry crumbs passing the formation and clogging a jar, The Ala-Moan's shake, the two flyers' payouts
- `src/saved_tests.rs` — the happy toast: whose spread he wears, his change, dance and pop, his place in the march, the wait that shows the last one and what cannot happen during it; the sandwiches: every pair of spreads, who is paid, and the pairs that are too late, too far or of two breads
- `src/pals_tests.rs` — the butter pals: when they come and go, what a round of patching gives back, the knife's reach, strike, rest and pay
- `src/music_tests.rs` — the song through the harness's virtual clock: the sidecar's eleven bindings and modes, the committed meter, the loop's end and the pluck line tiling it, the song after `init`, each moment's trigger and source (a fire on the cannon's, a bust on the game's with each kind's binding, a singe on the slice's and ended by its bust, a flyer's on its own and ended by its exit off the screen, the bonus, the cannon's last life), the frame's order, the stinger's notes held and released, the pause jam, the bob (on the beat's own frame, back within its seconds, the bodies untouched, at rest on a pause, a restart and a loss), the match start's identity rule, the missing bank
- `src/title_screen_tests.rs` — the title art and its menu
- `src/hud.rs`, `src/spawning.rs`, `src/achievements.rs`, `src/constants.rs` (the startup cards)

`src/test_support.rs` holds the shared fixtures; `step_quietly` sweeps the formation's pseudo-random crumbs and flyers after each frame unless the test placed them, `shoot_into` (or `spawn_test_shot` and `aim_shot`, for two shots landing on one frame) puts a jet under a slice or the flyer on the step that decides first contact, and `settle` and `poll` step with wall time between frames for the song's virtual clock.

**Paths:** assets and saves resolve through `engine_core::game_root!()` in main.rs (exe directory if it contains `assets/`, else `CARGO_MANIFEST_DIR`), so `cargo run` works from any cwd. Input bindings persist to `saves/input_settings.json`.

## Toast Busters (landed 2026-10-13)

The fifth of the Phase G Deion re-skins (`coordination/art-revamp/plan.md` § Batch 10 at the working-set root; Jesse's rulings R12–R16, the decisions D58–D69). In-game and in the window it is **TOAST BUSTERS**; the crate and `SpaceInvadersGame` keep their names, and the site names it **Toast Busters** at `/games/toast-busters/`, the former `/games/invaders/` redirecting there, and its web save keys are `beinsiculous.games.toast-busters.*`, with the former `beinsiculous.games.invaders.*` keys read at boot.

- **Art enters only through the sync.** `assets/sprites/sync.list` pins the `deion_assets` commit and lists the gameplay sheets beside the branding three; `python3 deion_assets/scripts/sync_sprites.py .` copies each PNG and its `.sheet.ron` in, and `--check` hashes the copies against the pinned blobs. Never hand-copy or hand-edit a file there — fix the master in `deion_assets` and re-sync. The working set's `scripts/check-sprite-sync.sh` runs that check over every game.
- **AI art follows the release policy in §6 of `deion_assets/DEION_STYLE.md`.** The synced
  copies keep their `ai_` prefix until Jesse's cleanup pass, so
  `deion_assets/scripts/check_no_ai_assets.sh assets` fails on a paid release that contains them.
- **Toast Busters' levels** (landed 2026-12-25) — six single-bread stages (`Plain Wraith` → `Rye.I.P.` → `Bagelgeist` → `Sour-Doom` → `Poptergeist` with odd-bounce pop-up → `Pain Perdu`) plus the Level 7 **Stay Pufft** giant croissant finale, inter-level § 5 flavor cards, and chaos-tier runtime toast shading.
- **The Toasted and the jars are baked from 3D models** (`_3d` sheets, DEION_STYLE.md §9). The model's script is the master; a fix is made there, baked, and synced in.
- Style SSOT: `deion_assets/DEION_STYLE.md`. Sheet clip names (the `.sheet.ron` sidecars) are the stable API between art and code; `art.rs` spells each one once.

## Music (RU-D2)

Toast Busters plays the 32-bar loopable arcade arrangement of **RU-D2** (D# minor)
through the engine's `GameMusic` and conductor. The editable project, patches,
recipes and complete build/install/audition instructions live in `music-source/README.md`.

- **The song** is `assets/ai/music/ai_toast_busters.mid` and its native-save sidecar:
  32 bars, explicit 4/4, 120 BPM, 480 PPQ (`500000` us/quarter = `64.0`-second loop
  ending on the actual `Drop 303 Sub` and `Drop Max Nasty` note-offs at tick `61440`).
  Backing spans `[1, 3, 5, 6, 8, 10]` of D# minor across the wah intro (bars 1–4), `Main`
  (held `Nasty Bass`, wah and `Lead 303`, bars 5–12), the solo 303 (bars 13–16), the
  octave-up wah break (bars 17–20), the `Droid Riser` build (bars 21–24) and the `Drop`
  (`Drop 303 Sub` under `Drop Max Nasty`, bars 25–32). Each section is a slice of the full
  song's own bars with its sounds fitted by measurement; the backing patches,
  `ru_d2_drums.evilkit`, `inserts.json` and `arrangement.json` are authored files that
  `compose.py` only references. All seven cue tracks stay in `{D#, G#, A#}` (`[3, 8, 10]`),
  avoiding semitones and tritones against every backing note. Background track names
  never select action parts.
- **AI quarantine remains**: `ai/music` and `ai_` prefixes stay until a human pass.
  Never hand-edit the map/fingerprint: the engine's native SongDocument remapper
  owns saving and verifies all declared presets and exact key coverage.
- **Eleven bindings, four source kinds**, every part `quantize: Off` (a quantized trigger in the
  loop's last beat would be parked on the seam and dropped):

  | binding | moment | part (mode) | instrument | source |
  |---|---|---|---|---|
  | `plain_wraith` | a Plain Wraith busted (`strike_invader`) | `bones` (Loop) | xylophone | the game's — the slice is gone in that call and its note rings on |
  | `rye_ip` | a Rye-I.P. busted | `bones` (Loop) | clarinet | the game's |
  | `bagelgeist` | a Bagelgeist busted | `bones` (Loop) | bells | the game's |
  | `sour_doom` | a Sour-Doom busted | `bones` (Loop) | bass | the game's |
  | `singe` | a Sour-Doom's first hit, which it survives | `bones` (Loop) | bass | the slice's own — the jet that busts it releases the note |
  | `shot` | a cannon fires (`update_one_cannon_fire`), once a fire, a fan included | `pluck` (AtSongPosition) | bass | the cannon's own |
  | `flyer` | a flyer enters the lane (`update_flyer`) | `chime` (Loop, one low stroke) | bells | the flyer's own |
  | `bonus` | the flyer busted (`check_flyer_hit`) | `bonus` (Loop, one high chord) | bells | the game's |
  | `hit` | a cannon hit (`player_hit`) | `hurt` (Loop, one low held note) | clarinet | the game's |
  | `clear` | the last slice busted (`check_win_condition`) | `clear` (Loop, the final reward chord) | clarinet | the game's |
  | `menu` | a move in the pause menu | `jam` (Loop, the counter-line) | clarinet | the menu's |

  The four kinds walk **one** short spectral motif on four original timbres, and a Sour-Doom's singe and bust share the
  bass, so the loaf has one timbre. A shot plucks the bass note written for that moment of the
  disco, always in the palette; the pluck line has no rest from tick 0 to the loop's end, which a test
  holds. **No binding for a Toasted's crumb**: no player act is behind it, forty slices firing at
  random would be a storm of triggers with no tune in it, and a crumb that lands is the `hit`. Bunker
  chips, shot cancels, The Ala-Moan's crumbs and the fleet's descent have none either.
- **The sources' lifecycle**: a flyer leaving the screen is despawned by `update_flyer`, which is
  its visibility exit — the engine ends its source in that frame's tail, with no call from the
  game. A cannon's last life despawns it in `player_hit`, ending its source; a surviving hit keeps
  the entity and the source. `start_game` and `reset_to_title` despawn what the match spawned, so
  the next match's cannon activates on its first fire.
- **The order within a frame** is `update_gameplay`'s: the shots (`update_firing`), the flyer
  entering, the busts and singes (each cannon's shots in order), the bonus, the hits, the clear.
  `Music.triggered`, built only in tests, records the frame's calls.
- **A match start decides by the song in the slot** (`GameMusic::restart`, from `start_game`, which
  every match start takes): none → requested again; the game's own → back to its top; another song
  (the Conductor panel's audition in the editor) → left alone.
- **The bob** — there is no grid here, the countertop's grout is the grid: on each bar line every
  live slice's art dips `BEAT_BOB_BAR_PIXELS` (4) below its spec's offset, on any other beat
  `BEAT_BOB_BEAT_PIXELS` (2; zero is bars only), and comes back up over `BEAT_BOB_SECONDS` (0.12 s).
  World Y is up, so a dip is a smaller `Sprite.offset.y`. **Only the sprites move**: the bodies that
  the landing and the bunkers read are never touched, so a dip never lands the fleet or chips a
  bunker. It is written after `update_gameplay`'s steps, while Playing; the fleet is put back at rest
  when the pause menu is up, on a restart, at the match's end and on the way to the title, so no dip
  is ever drawn without a beat under it.
- **The pause menu keeps the engine's labels**, and its hint says nothing of the jam: a hint that
  does overflows the engine's 300 px pause panel (insiculous_2d#202), and the text waits on that.
  Only the pause menu jams.
- **No recorded fallback.** A song that cannot play is logged once at `error` ("toast busters: the
  song could not play: …"), every trigger is refused and counted, and the game is as silent as it
  was before it had music; each match start asks again.
- **Telemetry**: every five seconds a `conductor=on …` line with the game's `shots`, `busted`,
  `singes`, `flyers`, `bonuses`, `hits`, `clears`, `jam_units`, `pulsed` and `refused`, at `info`
  when asked — `?telemetry=1` on the web page, `TOAST_BUSTERS_TELEMETRY=1` natively. `init` ends
  with `toast busters: init complete`, the line the boot measurement stops on.
- **The bank** is `assets/soundfonts/ai_toast_busters.sf2`: original CC0 MIDI Evil
  synthesis, finite exact-key zones, no third-party samples. Four legacy slots
  xylophone 13 / clarinet 71 / bells 14 / bass 32 now voice glass tones, filtered
  spectral reed, halo bells and dry toast thuds. The shared `bones` contract keeps
  singe and Sour-Doom bust alike in timbre; their source lifetime remains distinct.
  Shots use lower velocity than hits; bright bonus/clear chords answer the lead.
  `scripts/prepare_soundfont.sh` delegates to the shared engine builder via the
  game's thin `music-source/build.py`. Bank budget 4 MiB, MIDI 256 KiB, one layer
  per key and four triggered slots. All runtime assets preload on the web.
  Historical editor songs need their original bank and license restored separately
  from pre-migration revision a29cb45, never retargeted to the new bank.
- **Settings:** the engine's shared `SettingsMenu` opens from the title row and from the pause
  menu, both built from `settings_descriptor()` in `menu.rs`, which names what each
  `GameAction` does here. `main.rs` and the non-editor half of `web_entry.rs` name the studio
  slot and the `toast-busters` game slot. The title's Settings row answers to this machine's
  devices only (`MenuInput::read_local_title_confirm`), never to a Party Room guest. `settings_tests.rs`
  holds it.
- The latest build is `/games/toast-busters/v23/`, which says what letters are for and names each color; the next is v24. The editor, with the
  modelled jars, is `/playground/invaders/v13/`; its next build is v14.
  Keep the current and previous versions on the site for deploy overlap and rollback; older releases live in Git history. The four-place checklists in
  `src/web_entry.rs` must agree for every later release.

## Work tracking

Open work lives on the **Studio Board** (https://github.com/orgs/beinsiculous/projects/1)
as issues in this repo. **Always pass `-R beinsiculous/space_invaders`** — a bare `gh` command
resolves against the session's working directory, which is often the working-set root, so
it lists and files against the wrong repository.

```sh
gh issue list -R beinsiculous/space_invaders
gh api repos/beinsiculous/space_invaders/milestones --jq '.[] | "\(.title): \(.description)"'
```

Issues are grouped into **sprint milestones**; each description records the batch's
internal order and its gates. Take the next unblocked issue in a sprint, not an arbitrary
one. Claim by assigning yourself; close with `fixes beinsiculous/space_invaders#N` in the commit.

**Unfinished work becomes an issue.** Anything you don't finish — work you deferred, debt
you created, a follow-up you spotted — is filed before you report done. Never buried in a
doc, never left as a bare `TODO:`, never dropped. The `file-issue` skill carries the shape;
`sprint-planning` groups issues into shippable batches.

## Review workflow

The adversarial-review skill lives in `.claude/skills/`. `review/` is shared by every session at once, so claim your own `review/<subject>/` with a plain `mkdir review/<subject>` (no `-p`: an existing directory belongs to another session and is never touched). Approved plans go to `review/<subject>/plan.md` and are reviewed via `scripts/request-review.sh plan review/<subject>/plan.md --reviewer=kimi` BEFORE implementation. Commits over 100 changed lines are gated by `scripts/commit-review-hook.sh`; `ADV_REVIEWED=1` asserts a code-mode review actually happened and is not a skip. Skipping is the developer's call, made in the last lines of the commit message (`Adversarial-Review-Skipped: <reason over 10 characters>` and `Skip-Signed-Off-By: <name>`); an agent never writes those trailers — it asks instead. `review/` is gitignored transients. NOTE: `scripts/request-review.sh` and `scripts/commit-review-hook.sh` are copies — the canonical ones live in the working-set root, not in `insiculous_2d`. Never edit a copy: fix the root's and re-copy, and `scripts/check-skill-parity.sh` there reports any repo that drifted.
