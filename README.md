# Toast Busters

Space Invaders, re-skinned into the Deion world and built on the sibling
[`insiculous_2d`](../../insiculous_2d) engine. Deion — and Cubert in co-op — hold
the counter against four rows of the **Toasted**: haunted slices of bread marching
over four butter bunkers, while Maxwell's cake saucer and Jammer cross the lane
above them. Everything is pixel art drawn at one art pixel per window pixel.

## Running

```bash
cargo run                     # play
cargo run --features editor   # play inside the engine's scene editor
cargo test                    # run the headless suite
```

The same build runs in the browser at [beinsiculous.com/playground/toast-busters/](https://beinsiculous.com/playground/toast-busters/): the game inside the editor, layout only — the rules are compiled in and nothing you change there persists.

Requires the `insiculous_2d` engine checked out side by side
(`../../insiculous_2d`) — the Cargo dependency is a relative path.

## Controls

On a touch screen the controls are on the screen: left and right, and Fire, beside Menu, which pauses or goes back. Tap a menu row to choose it.

| Action | Player 1 | Player 2 | Gamepad |
|---|---|---|---|
| Move | A / D | ← / → arrows | Left stick / D-pad (pad 0 = P1, pad 1 = P2) |
| Fire (hold to auto-fire) | Space or mouse button | Enter | A |
| Move (mouse) | Mouse X (single player only) | — | — |
| Pause | Esc | Esc | Start |
| Menus: navigate / confirm / back | W/S, Space, Esc | ↑/↓, Enter, Esc | D-pad, A, Start |
| Collider debug overlay | F1 | F1 | — |

In **single player** Deion answers to BOTH input slots — WASD, arrows, and either
gamepad all drive him, and the mouse takes over on movement. In **2P co-op** Deion
is player 1 and Cubert player 2, each on their own slot. Bindings persist to
`saves/input_settings.json` (hand-editable JSON).

## Mechanics

- **One formation per match**, four rows of ten: **Sour-Doom** (30 points, takes
  two hits), **Bagelgeist** (20), **Rye.I.P.** (20) and **Plain Wraith** (10), top
  row down. The formation marches as one body: right until the outermost *live*
  column touches the bound, then it drops a step and reverses. Dead columns widen
  the march, and the pace ramps from a crawl to a sprint as the fleet thins. Bust
  the last Toasted to win.
- **Bagelgeist has a hole.** A shot that first touches a bagel inside its ring's
  hole passes through it — and goes on to whatever is above.
- **You lose** when a Toasted's body reaches the top of Deion's head height, or
  when every cannon runs out of lives (3 each). A lost life plays Deion's or
  Cubert's hurt; the cannon reappears at its start a moment later. In co-op a
  cannon out of lives leaves the field and its partner plays on.
- **Trigger discipline:** one shot in flight in Normal mode. Deion fires icicles,
  Cubert fires snowballs, and the Toasted drop burnt crumbs. A miss or
  cancellation resets your streak.
- **Ice shields** form when Cubert freezes a Toasted in place. Sour-Doom still
  needs two hits. Both players can shoot through the ice. It shatters on the
  first crumb or jam glob it blocks, or takes a marching enemy down with it.
  Cubert scores for the freeze and any enemy the shield breaks. Freezing the
  last Toasted wins the match.
- **Butter bunkers** chip away block by block — from your shots, the crumbs, and
  the Toasted chomping through them — and every block draws its bunker's damage
  state: intact, damaged, critical, melted.
- **The flyby lane:** Maxwell's cake saucer pays a mystery 50/100/150/300 bonus.
  Once in four flybys it is **Jammer** instead, who drops jam globs: a glob on a
  cannon jams it for a moment — no shot, no life lost. Busting Jammer pays 100.
- **Insane** speeds up the march 1.8×. Hold fire to launch Deion’s top icicle
  each time the next spike grows into place. Each player can keep four shots in flight.
- **Ridiculous** speeds up enemy fire 2.4×. Deion launches all five icicles in a
  fan. A fan can chip at most two butter blocks. Each bust counts toward
  Sharpshooter, and only a fan that misses every enemy breaks the streak.
  Cubert fires twin snowballs. Each player gets one volley in flight.
- **Insiculous** combines both enemy boosts and lets each player stack volleys.
- **Achievements** (11): clear and perfect-clear per chaos mode, a 10-bust
  Sharpshooter streak, Last Slice, and Saucer Hunter — persisted to
  `saves/space_invaders_achievements.json`.

## Still to come

Toast Busters' levels — one bread per level, the level cards, Poptergeist and Pain
Perdu, the toast shading by chaos tier, and Stay Pufft's finale — are their own batch
(`space_invaders#3`). The site names the game **Toast Busters** at `/games/toast-busters/`, the
former `/games/invaders/` redirecting there; its web save keys are `beinsiculous.games.toast-busters.*`,
with the former `beinsiculous.games.invaders.*` keys read at boot.

The art is quarantined AI-assisted pixel art (`ai_` prefix, synced from
`deion_assets`): it ships in free builds only until a person's cleanup pass.
