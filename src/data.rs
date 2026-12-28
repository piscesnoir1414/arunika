pub const GOODS: [&str; 7] = [
    "Food", "Wood", "Stone", "Gold", "Crystals", "Tomes", "Steel",
];
pub const BUILD: [&str; 10] = [
    "Palace",
    "Granary",
    "Sawmill",
    "Mine",
    "Market",
    "Barracks",
    "Academy",
    "Dragon Altar",
    "Forge",
    "Guild",
];
pub const PURPOSE: [&str; 10] = [
    "The Palace sets the level cap for buildings and heroes. A second builder joins you at level 3.",
    "The farms and mill supply food for recruits and expeditions.",
    "Woodcutters supply lumber for construction and training.",
    "Miners quarry the stone you need for buildings and weapons.",
    "Merchants bring in gold. Trade surplus resources here or buy what you need.",
    "Train three types of troops. Each upgrade lets your squads bring more soldiers into battle.",
    "Research permanent improvements to production and combat.",
    "Raise the level cap for dragons. Spend crystals from battles to strengthen your guardian.",
    "Use steel from expeditions and battles to upgrade weapons for every squad of one troop type.",
    "Send explorers in search of treasure. Their journeys continue while you are away.",
];
pub const SPECIAL: [&str; 10] = [
    "City report",
    "City report",
    "City report",
    "City report",
    "Trade",
    "Train troops",
    "Research",
    "Train dragons",
    "Forge weapons",
    "Send expedition",
];
pub const SCIENCE: [&str; 6] = [
    "Irrigation",
    "Architecture",
    "Logistics",
    "Tactics",
    "Defense",
    "Meditation",
];
pub const BONUS: [&str; 6] = [
    "City production +15%",
    "Build speed +25%",
    "Squad capacity +5",
    "Attack +6%",
    "Health +6%",
    "Energy gain +8%",
];
pub const CLAN: [&str; 3] = ["Surya", "Candra", "Bayu"];
pub const DRAGON: [&str; 3] = ["Agni", "Tirta", "Maruta"];
pub const GIFT: [&str; 3] = [
    "Legion attack +10%",
    "Legion health +15%",
    "City production +25%",
];
pub const BREATH: [&str; 3] = [
    "Firestorm burns every enemy squad.",
    "Ice Wave damages all enemies and freezes them for 3 seconds.",
    "Forest Wind heals your surviving squads and strikes all enemies.",
];
pub const CLASS: [&str; 3] = ["Infantry", "Archers", "Cavalry"];
pub const HERO: [&str; 9] = [
    "Baskara", "Laras", "Kirana", "Reksa", "Jati", "Wening", "Ratri", "Bara", "Sagara",
];
pub const TITLE: [&str; 9] = [
    "Shield of the East",
    "Eagle Eye",
    "Moon Princess",
    "Captain of the Strait",
    "Forest Warden",
    "Mountain Healer",
    "Dawn Mage",
    "Flame Conqueror",
    "Admiral",
];
pub const SKILL: [&str; 9] = [
    "Bulwark",
    "Arrow Rain",
    "Moonlight",
    "War Horn",
    "Poison Arrow",
    "Wellspring",
    "Eclipse",
    "Frenzy",
    "Tidal Wave",
];
pub const EFFECT: [&str; 9] = [
    "Deal 2x damage. All allies take 45% less damage for 5 seconds.",
    "Rain arrows on every enemy squad for 2.1x damage.",
    "Restore 19% health to each surviving allied squad.",
    "Deal 3x damage and boost allied attack by 40% for 5 seconds.",
    "Deal 4.5x damage and stun the target for 2 seconds.",
    "Restore 42% health to the weakest squad and shield it for 6 seconds.",
    "Deal 1.7x damage to all enemies and recover 22% health.",
    "Deal 5x damage, or 8x if the target has less than 40% health.",
    "Deal 1.8x damage to all enemies and stun them for 2.5 seconds.",
];
pub const UNLOCK: [u32; 9] = [0, 0, 0, 2, 5, 8, 13, 18, 23];
pub const REALM: [&str; 4] = [
    "Dewfall Valley",
    "Golden Sands",
    "Snow Peak",
    "Eclipse Crater",
];
pub const FOE: [&str; 4] = ["Mist Raiders", "Sand Legion", "Frost Guard", "Eclipse Host"];
pub const BOSS: [&str; 4] = [
    "The Plunderer",
    "Scorpion King",
    "Duke of Ice",
    "Kala Niskala",
];
pub const SITES: [&str; 28] = [
    "Pine Outpost",
    "Canary Village",
    "Root Fort",
    "Moss Bridge",
    "Lily Lake",
    "Eagle Cliffs",
    "Mist Keep",
    "Spice Road",
    "Old Market",
    "Dagger Hill",
    "Red Gate",
    "Silent Oasis",
    "Sun Pillar",
    "Sand Throne",
    "Frozen Strait",
    "Fir Village",
    "White Tower",
    "Sky Ridge",
    "Ice Well",
    "Storm Pass",
    "Snow Palace",
    "Scorched Earth",
    "Refugee Camp",
    "Cinder Fort",
    "Chains of Night",
    "Ember Village",
    "Dusk Pillar",
    "Kala's Throne",
];
pub const TALE: [(&str,&str);5]=[
    ("The Last Dawn", "For seven days the sun has hung at the horizon. Kala Niskala stole the four shards of the Sun Disc and scattered them among his commanders. In the last city with its lamps still burning, a dragon hatches in your hands. Raise a legion and bring back the dawn."),
    ("The Mist Lifts", "At the gates of the keep, the fishers raise your banner again. The first shard reveals a trail of wagon tracks heading east. Somewhere in the desert, a king has traded every drop of water for a night without end."),
    ("Rain on the Golden Sands", "As you lift the second shard, rain falls for the first time in twenty years. Through the thunder you hear a song drifting down from the mountain. A prisoner beneath the ice knows how to defeat Kala."),
    ("A Thawing Oath", "The duke kneels. He once swore to put out the sun to keep the volcano from erupting. Now he knows who stirred the mountain. He gives you the third shard and opens the road to the heart of the eclipse."),
    ("The Sun Returns", "Kala falls. The four shards fit together again, but your dragon refuses to set the Sun Disc in your crown. You entrust a shard to each island instead. From the valley to the crater, the bells of all four lands ring in the morning together."),
];
pub const RELICS: [(&str, &str, usize); 8] = [
    (
        "Canary Banner",
        "Increase attack by 14% for the entire legion.",
        25,
    ),
    (
        "Mist Lantern",
        "All heroes start battle with 35% more energy.",
        26,
    ),
    (
        "Golden Chalice",
        "Increase food, wood, stone and gold production by 40%.",
        21,
    ),
    (
        "Royal Hourglass",
        "Reduce the time for new building upgrades by 30%.",
        7,
    ),
    (
        "Snow Shield",
        "Increase the health of all allied squads by 18%.",
        17,
    ),
    (
        "Sky Stone",
        "Boost dragon magic by 40% and starting energy by 25%.",
        27,
    ),
    (
        "Ember Blade",
        "All troops perform basic attacks 15% faster.",
        31,
    ),
    (
        "Sun Disc",
        "Increase loot from map and tower battles by 50%.",
        20,
    ),
];
pub const DISPATCH:[(&str,&str,[&str;2],usize);8]=[
    ("Tracks in the Fields", "A fawn with crystal antlers has wandered into the fields. The ranger offers a reward for its return, but the farmers think it can lead them to water.",["Return the fawn","Find a spring"],1),
    ("A Ship Without Sails", "A merchant ship from a neighboring island has run aground in the river. The captain offers part of the cargo for repair timber. We could also help unload the ship.",["Repair the ship","Unload the cargo"],3),
    ("The Language of Stone", "A child has found a tablet in the mine. Its letters appear only in moonlight. Kirana could copy it for the library or take it to the altar.",["Copy the inscription","Offer the tablet"],2),
    ("A Rainy Season Kitchen", "Soldiers have opened a kitchen for displaced families. The smiths offer steel in exchange for supplies. The woodcutters have lumber to trade, too.",["Supply the smiths","Help the woodcutters"],0),
    ("An Invitation to the Arena", "A traveling archer has challenged your troops. Fund a tournament and she will teach them her technique. Renting out the arena would bring in gold.",["Hold a tournament","Rent out the arena"],4),
    ("A Meteor in the Hills", "A ball of fire fell beyond the hills last night. The miners could break open its shell or dig into the crater for the crystal at its core.",["Break the shell","Dig into the crater"],7),
    ("Grandfather's Map", "An old sailor hands you a map of an abandoned warehouse. The tide will soon cut off the entrance. We have time to search just one room.",["Supply room","Archive"],8),
    ("The Cracked Bell", "The tower bell cracked as it rang to welcome a group of monks. We can melt it down or repair it in time for their dawn ceremony.",["Melt down the bell","Repair the bell"],5),
];
pub const HELP: [(&str,&str);7]=[
    ("Your first city", "Click a building or its name. Upgrade the Palace to raise the level cap for other buildings. Resources accumulate automatically for up to 8 hours while away. Click the resource bar to see production. Switch city speed between 1x, 2x and 5x for free."),
    ("Lead your legion", "In Legion, choose a row and a hero. An assigned hero swaps places with the current leader. Each hero leads one troop type. Infantry beats cavalry, cavalry beats archers, and archers beat infantry. A favorable matchup gives a 30% bonus to basic attacks."),
    ("Conquer the islands", "Follow the gold paths on the map. Win either early branch to reach the crossroads, then clear both final branches to enter the keep. Earn extra stars by keeping all squads alive and winning in 28 seconds or less. Finish the story to unlock 28 elite Eclipse battles."),
    ("Command a battle", "Click an enemy squad to focus fire. Click again to cancel. Press A to toggle auto skills. At full energy, use 1, 2 or 3 for heroes and Q for your dragon. Choose one order per battle: Charge (Z), Guard (X) or Rally (C). Press Space to pause and issue orders."),
    ("Grow stronger", "Spend tomes on heroes, crystals on dragons and steel on weapons. Take new sites to recruit heroes. Replace losses at the Barracks, claim mission rewards, study at the Academy and send the Guild on expeditions."),
    ("News and relics", "Open News to help citizens and earn rewards. A new request arrives after 3 minutes of city time. Defeat each island boss and open its 15-star chest to earn relics. Equip up to two at once and switch them freely before battle."),
    ("Controls and saves", "Shortcuts: K for city, P for map, H for heroes, L for legion, N for dragons, M for missions and B for barracks. Right-click or press Esc to go back. F11 toggles fullscreen. Kingdoms save automatically. Closing during a battle discards the unfinished fight."),
];
