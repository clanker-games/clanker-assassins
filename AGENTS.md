# Clanker Assassins

A 3D co-op game for two on Clanker Engine, an engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. Two hired killers fill the pages of a book of contracts, some quiet and some loud. `docs/plan.md` is what the game is to be, in the owner's words and this plan's: read it first.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 640×360, and what is written over the scene is drawn at the window's own size (`WINDOW_DRAW_MAX`).
- In the rules lengths are meters: x to the east, y to the south, z up. The scene is eight units a meter (`place::M`), and a figure's bones are in centimeters.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the match: a `World` that implements the engine's `Game`, who is hit, what a hand does and when a page is filled. `place` is what every place is made of and the ways through it, `gallery`, `pier` and `lodge` are the three places, `people` everyone in it, `minds` what they see, hear and do of it, `player` one of the two, `pages` the contracts and what they pay, `gear` the guns, gear and kits the two carry, `belt` how they use them and what helps where, `things` what is thrown, set down, dropped and broken, `windows` the way through one, `traps` the deaths that look like bad luck, `dark` the house's power, `cameras` what watches the staff's side, `words` what people say, `nests` the marksman on a balcony, `pings` what one points out to the other, `plan` the sheet with the floor plan, `town` the city behind the walls, which is only drawn, `lessons` what a first player is told and when, `training` how a training room goes, `rooms` the nineteen of them and `school` what is written over them, `kept` what is saved between evenings and the stamps, `view`, `hud` and `panel` the picture, `bot` two players made of code, and `mate` the one of them who comes along with a player who is alone, inside the `World`. `tuning.toml` holds the look's numbers; what tests hold level is in `pages.rs` and `gear.rs`.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. A game that turns its view with the mouse sets `Game::LOOK` instead, never both: the window holds the mouse, `input.look` is how far it moved in the step, there is no pointer, and scripts write a move as `~dx,dy`. The guide has the rest.
- A game in 3D, one whose `draw` opens a `d.scene(camera)`, sets `const GPU_SCENE: bool = true;` in its `impl Game` with its first scene, so the window draws it on the GPU, sharper and several times faster. A test in `tests/world.rs` fails without it. Put layers, lights and blends before the scene, since one after it sends the frame back to the CPU. `sim` and its screenshots are the CPU's either way, and F3 in the window says which drew. "Scenes" in the guide has the rest.
- Any other key, a letter say, and a gamepad's shoulders, triggers and right stick reach the game only as actions of its own, `Game::ACTIONS`: `Action::new("ult", "Ultimate").key(Bind::Q).pad(Bind::PadRB)`, read with `input.held(ULT)` and named in text as `{ult}`. The player rebinds them in the menu's `Controls`, so never write a key's name in the game's text. Scripts hold one by its name, `ult:10`. "Actions" in the guide has the rest.
- The people are low poly, simple shapes in flat colors, and so is everything else: the owner turned down smooth, more realistic ones on 2026-12-24 ("lets go more low poly actually and stick with that"). A person is a body (head and hands) in an outfit of a paint, any of each together (`src/look.rs`), since the owner wants "unique outfits and changing colors of outfits" to know people by. The parts are solids of `assets/people.mesh`, which `examples/people.rs` makes and nobody edits by hand: change it and run `cargo run -q --release --example people`. A solid's color cannot be changed as it is drawn, so each paint is a set of solids. `src/figure.rs` has the bones and poses them.
- To see it: `cargo run -q --release --example shots` draws the people in `out/shots`, `--example frame -- PAGE SCRIPT OUT` a moment of a page as the window does, and `--example film -- PAGE SEED OUT SECOND...` moments of a page that the two bots play. `--example bots -- PAGE[:easy|:hard] SEEDS` says what came of their runs, `--example rooms -- OUT [ROOM]` draws each step of the training rooms, `--example kits -- PAGE SEEDS` what each pair of kits comes to there, `--example guns -- OUT` draws the guns and the gear, and `--example scene` a page from anywhere at any moment.
- `tests/balance.rs` has the two bots fill every page and holds the kinds level, `tests/gear.rs` holds every gun, piece of gear and kit to what it says, `tests/pier.rs` and `tests/lodge.rs` the second and third place and what every place has to be, `tests/rollback.rs` plays a match between two machines over a bad line, `tests/training.rs` goes through every training room by the hand in `tests/pupil`, alone and by two, `tests/people.rs` holds the looks and poses, `tests/world.rs` the assets, the book, the lessons and the GPU's frames, and `tests/dependencies.rs` the dependencies.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- A new thing the two can do gets a room, or a scene in one (`src/rooms.rs`), and its step in `tests/pupil/mod.rs`: the tests fail at a step no one knows how to do. `room = 3` with `begin = true` in `tuning.toml` opens the game in the third.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture and `cargo sim sound --page` a page for the owner to hear and judge every sound on, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
