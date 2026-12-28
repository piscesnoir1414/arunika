# Arunika: Throne of Dawn — Player Guide

## Your first five minutes

1. Extract the Windows ZIP and run `Arunika.exe`. Choose **New game** or open **Choose kingdom** and select an empty slot. Type a name of up to 16 letters, digits, spaces or hyphens. A blank name defaults to Arunika.
2. Choose a house, click **Raise the banner**, then **Enter city**. Your house determines your permanent bonus and first dragon.
3. Click the **Palace** in the center and choose **Upgrade**. While the builders work, open **News** in the upper right and decide how to help the city. When the Palace reaches level 2, open **Missions** and claim your reward.
4. Select **Map → Pine Outpost → Start battle**. Your starting formation already has favorable matchups in all three rows. Leave **Auto** on for your first fight. Try **Charge** when the squads meet.
5. Capture another site to recruit Reksa. Open **Heroes** to inspect his War Horn, then try him in the top row under **Legion**. Push the Palace to level 3 for a second builder.

## Houses and dragons

| House | Permanent bonus | Starting dragon | Skill |
| --- | --- | --- | --- |
| Surya | +10% attack | Agni | Firestorm damages all enemies. |
| Candra | +15% health | Tirta | Ice Wave damages and freezes enemies for 3 seconds. |
| Bayu | +25% city production | Maruta | Forest Wind damages enemies and heals surviving allies. |

You can switch dragons without changing your house. Agni, Maruta and Tirta unlock at 6, 8 and 10 captured campaign sites respectively if you did not start with them. Open **Dragons**, select a portrait, then choose **Choose guardian**. Upgrade the Dragon Altar to raise the dragon level cap.

## Manage the city

Click the resource bar to see all seven stockpiles and production rates. **1x / 2x / 5x** controls city time. Construction, research, training and expeditions can run together. The Palace sets the level cap for other buildings. Buildings reach level 10.

| Building | What to do there |
| --- | --- |
| Palace | Raise the hero cap and unlock higher building levels. |
| Granary, Sawmill, Mine | Produce food, wood and stone. |
| Market | Collect gold over time and trade batches of 100, 500 or 1,000 resources. Buying costs 2 gold per unit; selling returns 1 gold per 2 units. |
| Barracks | Train infantry, archers and cavalry. Upgrade to bring more soldiers per squad. |
| Academy | Research Irrigation, Architecture, Logistics, Tactics, Defense and Meditation. Each level adds the listed bonus. |
| Dragon Altar | Spend food, gold and crystals on dragon levels. |
| Forge | Spend stone, gold and steel to improve weapons for an entire troop type. |
| Guild | Send one expedition at a time. Crystal Cave yields crystals, Ancient Ruins yield tomes, and Steel Mine yields steel. All three also return wood and stone. |

**News** offers two choices with different costs and rewards. A new request arrives three minutes of city time after your decision. There is no penalty for waiting. The mission panel in the top left takes you to the next objective or an unclaimed reward.

## Assemble a legion

Open **Legion**, select a row on the left, then a portrait on the right. Selecting a hero already in the formation swaps the two rows. Heroes of the same troop type share the available reserves. A short supply can leave two rows understrength.

**Infantry beats cavalry, cavalry beats archers, and archers beat infantry.** A favorable matchup boosts basic attack damage by 30%. Check each row on the pre-battle screen. Your power rating is an estimate; it does not predict when a stun, shield or heal will land.

| Hero | Troops | Unlock | Skill |
| --- | --- | --- | --- |
| Baskara | Infantry | Start | Bulwark strikes one enemy and protects the legion. |
| Laras | Archers | Start | Arrow Rain hits every enemy. |
| Kirana | Cavalry | Start | Moonlight restores 19% health to surviving allies. |
| Reksa | Infantry | 2 sites | War Horn strikes one target and raises allied attack. |
| Jati | Archers | 5 sites | Poison Arrow hits and stuns one target. |
| Wening | Cavalry | 8 sites | Wellspring heals and shields the weakest squad. |
| Ratri | Infantry | 13 sites | Eclipse damages all enemies and heals Ratri. |
| Bara | Archers | 18 sites | Frenzy deals extra damage to a target below 40% health. |
| Sagara | Cavalry | 23 sites | Tidal Wave hits and stuns all enemies. |

Spend tomes and gold in **Heroes**. Only new campaign captures count toward recruitment. Replaying won sites still yields resources.

## Fight a battle

Basic attacks are automatic. Click an enemy squad to focus your legion on it; click again to resume normal targeting. **Auto** lets heroes and your dragon use their skills as soon as they are ready. Switch to **Manual** to time them yourself. Battles have a 90-second limit, and battle speed cycles independently through 1x, 2x and 3x.

Choose **one** tactical order per battle once the armies meet. You can give orders and select a target while paused.

| Key | Order | When to use it |
| --- | --- | --- |
| Z | Charge | Gain 40% attack for 5 seconds. Time it just before your strongest skills. |
| X | Guard | Take 45% less damage for 6 seconds. Use it before a boss strikes. |
| C | Rally | Clear stuns and restore 18% health to surviving squads. Use it before a weakened row falls. |

Fallen squads cannot be healed during that fight. A portion of your casualties is deducted from the city reserves afterward. Retreating costs troops and forfeits loot. Train replacements at the Barracks.

## Islands, relics and the Tower

Follow the gold paths across Dewfall Valley, Golden Sands, Snow Peak and Eclipse Crater. The first fork lets you take either route to the crossroads. Clear both approaches to the island boss. Use the arrows beside the island name to return to earlier maps.

- **Stars:** One for victory, one for preserving all three squads and one for finishing within 28 seconds. Your best score stands. Each island has 21 stars and a chest that opens at 15.
- **Relics:** Claim one from each island boss and one from each chest. Equip two in the city. You can change them before a battle at no cost.
- **Council:** The first victory over an island boss grants a permanent choice: +12% city production or +4.5% attack. If you postpone the decision, return to that island and open **Royal council**.
- **Tower:** Enter from the top right of the map. A boss guards every fifth floor. Come back with a stronger formation if you get stuck.
- **Eclipse Mode:** Complete the story to unlock 28 elite battles with triple loot. Your city and legion carry over. Eclipse stars have their own record. Choose **Back to campaign** to return.

## Controls

| Input | Action |
| --- | --- |
| Left click | Select a button, building, portrait or target |
| Right click / Esc | Go back, open settings from the city or map, or request retreat in battle |
| F11 | Toggle fullscreen |
| K / P | City / map |
| H / L | Heroes / legion |
| N / M / B | Dragons / missions / barracks |
| Space / A | Pause or resume battle / toggle automatic skills |
| 1 / 2 / 3 / Q | Activate a charged hero or dragon skill |
| Z / X / C | Charge / Guard / Rally |

Navigation shortcuts work from the city and map. Open the gear icon for separate music and effects volume, fullscreen, reduced motion and **Save and return to title**.

## Saves and recovery

The game saves automatically and when you exit. To move your kingdoms, close the game and copy the entire `%LOCALAPPDATA%\Arunika-English` folder to the same location on the other PC. Paste that path into File Explorer to open it. Keep a separate backup before replacing files.

- `kingdom0.json` through `kingdom2.json` hold the three slots. A readable `.bak` is used automatically if the primary save cannot be loaded. Deleting a slot in the game removes both copies.
- `settings.json` stores preferences and the last selected slot. Use **Choose kingdom** to switch saves. Run only one copy of the game at a time.
- Production and jobs advance for up to eight hours at 1x while the game is closed. Your city cannot be attacked while you are away.
- Finish battles before quitting. If you close the game mid-battle, you must start that fight again from the map. A victory saved before a story scene will still show that scene when you return.
- The English edition uses a separate folder from the Indonesian edition. It does not import existing kingdoms automatically.

If saving fails, check free disk space and write access to your local application data folder. Keep the game open until you can save successfully. For credits and dependency licenses, see `THIRD_PARTY_NOTICES.txt` in the release folder.
