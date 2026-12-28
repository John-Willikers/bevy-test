# bevy-test

A cozy 3D warehouse tidy-up game, made with [Bevy](https://bevy.org) 0.20 and
[Avian](https://github.com/avianphysics/avian) physics. It is at an early
stage: for now you can walk around a warehouse with 1,152 items on the floor.

## Run it

You need [Rust](https://rustup.rs) 1.97.1 or newer and, on Linux, Bevy's
[system libraries](https://github.com/bevyengine/bevy/blob/latest/docs/linux_dependencies.md).

```sh
cargo run             # play
cargo run --release   # play with full optimisation
cargo run -- --seed 42 # repeat a layout; the log shows the seed of each mess
cargo test            # run the tests
cargo run -- --gallery bakery   # look at one department's item models
```

The first build takes several minutes, because the dependencies are optimised
even in dev builds; physics is too slow otherwise. Later builds take seconds.

### Controls

| Key | Action |
|---|---|
| Mouse | Look around |
| W A S D | Walk |
| Shift | Run |
| Space | Hop |
| E | Shop, while at the counter |
| Left click (hold) | Pick up items, or take them out of an open box |
| Right click (hold) | Pack items in a box, or tape a full one |
| Left click on a taped box | Lift it |
| Right click with a box | Put it on its department's shelves, or on the pallet |
| Mouse wheel | Select an item in the basket |
| Q | Drop the selected item |
| Tab (hold) | Show progress by department |
| Esc | Pause or resume |

### The saved game

The game saves itself every minute, on pause, after a purchase and on exit.
Continue in the main menu goes on from there. There is one saved game,
`save.json` in this folder:

| System | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\Warehouse Tidy-Up` |
| macOS | `~/Library/Preferences/Warehouse Tidy-Up` |
| Linux | `~/.config/Warehouse Tidy-Up` |

Set the environment variable `WAREHOUSE_SAVE_FOLDER` to use another folder, for
example to try something without touching your own game. A file that can't be
read is kept as `save-damaged-1.json`. The web build doesn't save.

### From Vibe IDE

The Run button has these targets (`.vibe/run.toml`):

| Target | What it does |
|---|---|
| `dev` | Runs the game and patches edited systems into it. Needs the Dioxus CLI: install it in Settings > Server setup |
| `run` | Runs the game with the `dev` feature, without code patching |
| `build` | Makes a release build in `target/release/` |
| `web` | Builds the game for the browser and serves it. Needs Docker |
| `dev-setup` | Checks the fast-compile setup, which this project already has |

The `dev` Cargo feature adds dynamic linking, hot patching and remote control
of the running game (`src/dev_tools.rs`). Release builds don't have it.

## Code

Each area of the game is a plugin in its own file, added in `src/main.rs`.
Areas only talk to each other through the types and messages in `src/core.rs`.

- `src/catalogue.rs`: the 96 item kinds, 12 for each of the 8 departments
- `src/models.rs`: turns recipes into meshes and spawns items; the recipes are
  in `src/models/food.rs` and `src/models/household.rs`
- `src/gallery.rs`: the debug view behind `--gallery`
- `src/carry.rs`: finding what the player looks at, picking up and dropping
  items (left click, Q) and the basket (mouse wheel)
- `src/packing.rs`: the boxes at the station, packing and taping; the rules are
  in `src/packing/rules.rs`, and F5 fills a box in debug builds
- `src/shelving.rs`: lifting taped boxes, putting them on the shelves or the
  pallet, and winning; in debug builds F6 brings a full box and Shift+F6
  shelves all the others (`src/shelving/debug_key.rs`)
- `src/player.rs`: walking, looking around and pushing loose items aside
- `src/ui.rs`: the menus and the in-game display; `src/ui/style.rs` has the
  shared panels, labels and buttons
- `src/shop.rs`: earning coins and the shop; what the upgrades cost and do is in
  `src/shop/upgrades.rs`. In debug builds, C gives 100 coins
- `src/warehouse.rs`: the room and everything that stands in it; the sizes and
  places are in `src/warehouse/layout.rs`
- `src/spawning.rs`: makes the mess while the game loads; the places of the
  items are decided in `src/spawning/layout.rs`
- `src/save.rs`: saving and continuing; what is in the file, and which files are
  accepted, is in `src/save/format.rs`
- `src/audio.rs`: sounds, music and celebration effects, all made in code; in
  debug builds the number row sends the messages that set them off
  (`src/audio/debug_keys.rs`)

## Random fact

Wombats produce cube-shaped poo, which makes them the only animal qualified to
stack a warehouse shelf without boxes.
