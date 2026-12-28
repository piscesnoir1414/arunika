# Arunika: Throne of Dawn

**A single-player kingdom strategy game for Windows x64.** Build a city, raise a dragon and lead three squads across four islands. The entire game runs offline, including the campaign, music and local saves.

**[Download the Windows ZIP](https://github.com/piscesnoir1414/arunika/releases/latest/download/Arunika-English-Windows-x64.zip)** · [Player guide](GUIDE.md) · [Release notes](CHANGELOG.md) · [Build from source](docs/DEVELOPMENT.md)

![The title screen overlooks a cliffside castle and the last sunset over the sea.](docs/images/title.png)

## Start playing

1. Download **Arunika-English-Windows-x64.zip** from [Releases](https://github.com/piscesnoir1414/arunika/releases/latest). Select **Extract All** in File Explorer and open the `Arunika` folder.
2. Run **Arunika.exe**. No installer, account, internet connection or Rust installation is needed to play. The Windows executable is unsigned.
3. Select **New game**, name your kingdom, choose a house and click **Raise the banner**. Upgrade the Palace, then take your starting legion to **Map → Pine Outpost**.

The interface, story and guides are in English. The game opens in a resizable 1280 × 720 window. Press **F11** for fullscreen. Open **Settings** to reduce motion or adjust music and sound effects separately.

## Four islands, four shards

The sun has been stuck on the horizon for seven days. Kala Niskala has divided the Sun Disc among his commanders. In the last city with its lamps still burning, a dragon hatches in your hands.

| Build the capital | Choose a route |
| :---: | :---: |
| ![The capital with its ten buildings and Dragon Altar](docs/images/city.png) | ![Branching routes and star ratings on Snow Peak](docs/images/snow-peak.png) |
| **Recruit a legion** | **Break the siege** |
| ![The Heroes screen showing Laras and her Arrow Rain skill](docs/images/heroes.png) | ![Agni breathing fire across three lanes at Mist Keep](docs/images/mist-keep.png) |

### Choose a house

| House | Lasting advantage | First dragon |
| --- | --- | --- |
| **Surya** | +10% legion attack | Agni burns every enemy squad. |
| **Candra** | +15% legion health | Tirta freezes the enemy line. |
| **Bayu** | +25% city production | Maruta heals allies while striking enemies. |

Your house stays with you. You can unlock and switch between all three dragons as you capture new sites. [See the house selection screen](docs/images/houses.png).

### From the first patrol to Eclipse Mode

- **City:** Upgrade ten buildings, trade resources, research six disciplines and send expeditions for rare supplies. Decide how to help citizens in eight recurring events. Complete 18 royal missions.
- **Legion:** Recruit nine heroes and choose three to lead your rows. Match infantry against cavalry, cavalry against archers, and archers against infantry. Equip up to two of eight relics.
- **Battle:** Focus fire on a dangerous squad or let each row hold its own. Time hero skills and dragon attacks manually or use Auto. Each battle allows one tactical order: Charge, Guard or Rally.
- **Campaign:** Follow branching routes through 28 sites, face four bosses and earn up to 84 stars. Each liberated island offers a permanent council blessing.
- **After the ending:** Revisit all 28 sites in Eclipse Mode for a separate star record and triple loot, or climb the Tower to face a boss every fifth floor.

![The city at night, with lit windows along the river and a dragon guarding the altar](docs/images/night.png)

## Controls and saves

| Action | Input |
| --- | --- |
| Select / go back | Left click / right click or Esc |
| City, map, heroes, legion | K, P, H, L |
| Dragons, missions, barracks | N, M, B |
| Pause a battle / toggle automatic skills | Space / A |
| Hero skills / dragon skill | 1, 2, 3 / Q |
| Charge, Guard, Rally | Z, X, C |

Three kingdoms can be saved locally under `%LOCALAPPDATA%\Arunika-English`. The game keeps rolling backups and calculates up to **eight hours** of production and pending work when you return. Finish a battle before exiting to record its result. See [Saves and recovery](GUIDE.md#saves-and-recovery) to move a kingdom to another PC.

## For developers

The game uses **Rust 2021**, **Macroquad**, **Serde** and **serde_json**. The repository includes the artwork, audio, fonts and generation scripts. A normal build embeds the ready-made assets directly into the executable.

```powershell
git clone https://github.com/piscesnoir1414/arunika.git
cd arunika
cargo run --release --locked
```

The [development guide](docs/DEVELOPMENT.md) covers the Windows toolchain, offline builds, source layout, tests, screenshots and packaging. Read [CONTRIBUTING.md](CONTRIBUTING.md) for bug reports and pull requests.

## Credits and permissions

Arunika uses original pixel art and synthesized music and effects. Alegreya SC and Nunito Sans are distributed under the SIL Open Font License. See [third-party notices](THIRD_PARTY_NOTICES.txt) for font and library terms. No open-source license has been granted for the original game code, artwork, writing or audio.
