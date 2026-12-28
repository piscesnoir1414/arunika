# Development and release guide

The release target is 64-bit Windows. The game is a single Rust binary. Python is only needed for the optional Windows packaging and GUI tests or for regenerating assets.

## Build and run

Install [Rust with rustup](https://rustup.rs/) and the Windows build tools for your selected toolchain. For the standard MSVC toolchain, install the Visual Studio Build Tools **Desktop development with C++** workload and a Windows SDK. The published 1.0.0 binary was built with stable Rust for `x86_64-pc-windows-gnu`.

Run these commands from the repository root in PowerShell:

```powershell
rustup component add rustfmt clippy
cargo build --release --locked
.\target\release\Arunika.exe
```

`Cargo.lock` pins the dependency versions. A first build needs network access to populate Cargo's package cache. For an offline build on the same PC and toolchain, prepare the cache once, then use `--offline`:

```powershell
cargo fetch --locked --target x86_64-pc-windows-gnu
cargo build --release --locked --offline
```

Use `x86_64-pc-windows-msvc` in the fetch command if that is your active toolchain. `rustc -vV` reports its host triple. `build.rs` provides an `imm32` import-library alias on 64-bit Windows GNU only.

## Code map

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Window, page history, settings, save scheduling, game loop and gallery mode |
| `src/game.rs` | Serializable kingdom, validation, jobs, economy, missions, progress and backups |
| `src/battle.rs` | Squad statistics, targeting, skills, tactical orders, victory conditions and loot |
| `src/data.rs` | English text, hero unlocks, islands, encounters, events and tutorial pages |
| `src/ui.rs` | Embedded assets, virtual coordinates, text layout, drawing, input and sound |
| `src/home.rs` | Title screen, kingdom selection, settings, story scenes and return report |
| `src/kingdom.rs` | City, day/night lighting, map routes, council, chests and building upgrades |
| `src/management.rs` | Heroes, dragons, formation, trade, training, research, relics and missions |
| `src/combat.rs` | Battle preparation, time stepping, animations, controls and results |
| `src/tests.rs` | Campaign, economy, persistence and combat regression tests |

The city simulation advances to the next job completion before recalculating production rates. This ensures that an offline building upgrade affects only the remaining interval. Battles use separate speed controls and subdivide frame time into steps of at most 1/60 second. The city keeps advancing during a tactical pause.

## Check a change

```powershell
cargo fmt -- --check
cargo clippy --release --locked --all-targets -- -D warnings
cargo test --release --locked -- --nocapture
cargo build --release --locked
```

The nine tests include a campaign simulation for each house using earned resources, all 84 campaign stars, an equipped endgame fixture for 28 Eclipse battles and 30 Tower floors, and save round trips for pending scenes. The tests do not require a graphical desktop.

For a visual review on a Windows desktop, use:

```powershell
cargo run --release --locked -- --gallery
python art/playtest.py target/release/Arunika.exe
```

Gallery mode renders 34 example screens into `captures/` using sample kingdoms. It ignores player slots and suppresses save writes. The README uses selected captures: `00` title, `02` houses, `05` city, `14` heroes, `26` Mist Keep, `27` night and `29` Snow Peak. Copy refreshed images to `docs/images/` after checking their layout.

The GUI test uses Python 3.11+ and the Windows standard library. It launches an isolated copy of the game five times on an interactive desktop. It checks kingdom creation, construction, the first victory, mission rewards, reopening, a damaged primary save, offline work, window resizing and dragon training. A prepared late-game save then exercises the final boss, a close on the results screen, the restored ending, the last council and the first Eclipse battle. The ending checks wait for saved state rather than assuming a fixed frame rate. On failure, the synthetic test kingdom is retained under `captures/` for diagnosis. This is a targeted smoke test; full campaigns run in simulation.

For optional click-by-click screenshots, install Pillow and set `$env:ARUNIKA_PLAYTEST_CAPTURES='1'` before running the GUI test. Screenshots are saved under `captures/playtest/` only while the game is the foreground window. Unset the variable afterward with `Remove-Item Env:ARUNIKA_PLAYTEST_CAPTURES`.

## Save format

The English edition writes JSON under `%LOCALAPPDATA%\Arunika-English`. `kingdom0.json` through `kingdom2.json` hold the player slots. Writes use a temporary file, preserve a valid previous save as `.bak`, and rename the temporary file into place. Loading tries the backup if the primary is missing or invalid. `settings.json` holds display, volume and last-slot preferences.

When changing `Game`, provide a compatible default or a migration, validate any stored indices before use, and test old saves. Keep asset and content ordering stable: several arrays use numeric indices in saved games. Never commit personal saves.

## Assets

The `assets/` directory is sufficient for compilation. To regenerate the procedural graphics or audio, use a disposable working copy and a Python virtual environment. The scripts overwrite their corresponding files.

```powershell
python -m venv .venv
.\.venv\Scripts\python -m pip install Pillow numpy soundfile fonttools
.\.venv\Scripts\python art/paint.py
.\.venv\Scripts\python art/lands.py
.\.venv\Scripts\python art/people.py
.\.venv\Scripts\python art/sound.py
```

`paint.py` draws the city, buildings and title landscape. `lands.py` produces map and battle backgrounds. `people.py` draws portraits, soldiers, dragons, icons and the Windows icon. `sound.py` synthesizes the two music loops and seven sound effects. Rebuild after changing embedded files.

The title font is Alegreya SC Bold. To instantiate the bundled Nunito Sans variable font for the body text:

```powershell
.\.venv\Scripts\python -m fontTools.varLib.instancer assets/nunito-source.ttf wght=730 opsz=10 wdth=96 YTLC=500 -o assets/body.ttf
```

See the [Alegreya SC license](../assets/AlegreyaSC-OFL.txt) and [Nunito Sans license](../assets/NunitoSans-OFL.txt).

## Package a Windows release

1. Update `Cargo.toml`, `Cargo.lock`, the version label in `src/home.rs`, and the [changelog](../CHANGELOG.md). Review `cargo tree --locked` against the [third-party notices](../THIRD_PARTY_NOTICES.txt) when dependencies change.
2. Run the checks above. Use the default Cargo target directory and a native Windows x64 host for packaging.
3. Build and prepare the player files:

   ```powershell
   cargo build --release --locked
   python art/release.py
   python art/playtest.py Arunika.exe
   Get-FileHash .\dist\Arunika-English-Windows-x64.zip -Algorithm SHA256
   ```

4. The packaging script copies `target/release/Arunika.exe`, adds an Explorer icon, writes a ZIP with the player guide and third-party notices, verifies the archive and writes `dist/SHA256SUMS.txt`. Compare the displayed hash with that file. The script does not sign the executable.
5. Tag the tested commit as `vMAJOR.MINOR.PATCH`. Attach the ZIP and `SHA256SUMS.txt` to the corresponding GitHub Release. Keep binaries, intermediary builds and working captures out of Git.
