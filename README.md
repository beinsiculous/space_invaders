# Toast Busters

Space Invaders, re-skinned into the Deion world and built on the sibling
[`insiculous_2d`](../../insiculous_2d) engine. Two jelly jars hold
the counter against four rows of the **Toasted**: haunted slices of bread marching
over four butter bunkers, while Maxwell's cake saucer and The Ala-Moan cross the lane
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

In **single player** the wide jar answers to BOTH input slots — WASD, arrows, and either
gamepad all drive it, and the mouse takes over on movement. In **2P co-op** the wide jar
is player 1 and the narrow jar player 2, each on their own slot. Bindings persist to
`saves/input_settings.json` (hand-editable JSON).

## Pick your preserves

The first time you play the desktop game it asks you to make your player: a name,
a code of up to three characters that marks your jar and score in co-op, a color,
a jar and a lid. **Play** keeps what is filled in, and **Use a saved player** picks someone
already here. After that it just starts. Two players cannot share a code.

Open **Profile** on the title screen to change any of it. Pick a seat, then choose a saved player or **New player**. You can keep up to
16 players in this game. Type a nickname or use the D-pad to pick a letter,
press A on **Add letter** and finish with **Use name**. Select a player
assigned to the other seat to swap places. The controls stay with each seat.

Choose strawberry, grape, choco-nut or peanut butter, then try a gold lid,
gingham, a crown, frosting or bare glass.
Change **Pose** to see the jar move, fire or take a hit. Turn **Animate**
off to step one frame at a time. **Apply** keeps your changes. Wait for
**Saved** before closing the game. Guests dress for the session.

During a match, pause and open **Profile** to change the look of either local
jar. **Cancel** discards edits. Shots already in flight keep their flavour.
Both seats can wear the same lid. Watch the codes above the jars. A new code shows from the next match.
Scores and achievements stay shared on this device.

Your roster lives in this browser or in the native game settings folder.
If you see **Session only**, you can keep playing. Use **Retry save** after
a temporary failure. **Reload players** discards session changes after
confirmation. **Back up and replace** preserves a damaged file before
replacing it. A newer or unreadable file stays untouched.

## Mechanics

- **One formation per match**, four rows of ten: **Sour-Doom** (30 points, takes
  two hits), **Bagelgeist** (20), **Rye.I.P.** (20) and **Plain Wraith** (10), top
  row down. The formation marches as one body: right until the outermost *live*
  column touches the bound, then it drops a step and reverses. Dead columns widen
  the march, and the pace ramps from a crawl to a sprint as the fleet thins. Bust
  the last Toasted to win.
- **Bagelgeist has a hole.** A shot that first touches a bagel inside its ring's
  hole passes through it — and goes on to whatever is above.
- **You lose** when a Toasted's body reaches the top of the wide jar, or
  when every cannon runs out of lives (3 each). A hit squashes the jar.
  The cannon reappears at its start a moment later. In co-op a
  cannon out of lives leaves the field and its partner plays on.
- **Trigger discipline:** one shot in flight in Normal mode. Both jars fire
  the same jelly jets, and the Toasted drop burnt crumbs. A miss or
  cancellation resets your streak.
- **Butter bunkers** chip away block by block — from your shots, the crumbs, and
  the Toasted chomping through them — and every block draws its bunker's damage
  state: intact, damaged, critical, melted.
- **The flyby lane:** Maxwell's cake saucer pays a mystery 50/100/150/300 bonus.
  Once in four flybys it is **The Ala-Moan** instead, a Texas toast who shakes down
  dry crumbs: they clog a jar for a moment — no shot, no life lost. Saving him pays 100.
- **Nobody eats plain toast**, and that is all that ails them. The hit that would finish
  a Toasted turns it into a happy toast wearing your spread, who dances and pops away.
- **The butter pals** turn up once a level, when a bunker is badly melted. The butter
  stick patches it up and goes home; the butterknife stays and butters any Toasted that
  gets down to the bunkers. Nothing can hurt them, and nobody scores for what he saves.
- **Save two neighbours within half a second** and they clap into a sandwich with both
  spreads inside. Each of them pays its points again to whoever saved it.
- **Insane** speeds up the march 1.8×. Hold fire to send rapid jets
  as the jar refills. Each player can keep four shots in flight.
- **Ridiculous** speeds up enemy fire 2.4×. Each jar launches five jets
  in a fan. A fan can chip at most two butter blocks. Each bust counts toward
  Sharpshooter, and only a fan that misses every enemy breaks the streak.
  Each player gets one volley in flight.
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
