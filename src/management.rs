use super::*;

fn purse(u: &Ui, g: &Game) {
    rect(0., 0., 1280., 70., INK);
    for i in 0..7 {
        let x = 94. + i as f32 * 160.;
        u.icon(i, x + 11., 33., 33.);
        u.fit(GOODS[i], x + 37., 20., 15., 98., MUTED);
        u.fit(short(g.goods[i]), x + 37., 42., 18., 105., TEXT)
    }
}
fn progress(u: &Ui, g: &Game, group: usize, hint: &str) {
    if let Some(job) = g.busy(group) {
        u.mid(
            format!("{}   •   {}", job.work.name(), clock(job.left)),
            640.,
            583.,
            19.,
            800.,
            MINT,
        );
        bar(343., 608., 594., 12., 1. - job.left / job.total, MINT)
    } else {
        u.mid(hint, 640., 595., 18., 890., MUTED)
    }
}
impl App {
    pub fn relics(&mut self, u: &Ui, i: usize) {
        if u.panel(
            978.,
            538.,
            format!("Relics   •   {} / 2 equipped", self.g.equipped()),
        ) {
            self.back();
            return;
        }
        for j in 0..8 {
            let x = 181. + (j % 4) as f32 * 232.;
            let y = 173. + (j / 4) as f32 * 127.;
            let owned = self.g.owns(j);
            let equipped = self.g.relics[j];
            frame(
                x,
                y,
                222.,
                119.,
                if i == j || u.over(x, y, 222., 119.) {
                    BOX
                } else {
                    INK
                },
                if i == j {
                    SUN
                } else if equipped {
                    MINT
                } else {
                    EDGE
                },
            );
            u.icon(RELICS[j].2, x + 111., y + 41., 57.);
            if !owned {
                rect(x + 79., y + 8., 64., 66., alpha(INK, 0.61));
                u.icon(22, x + 135., y + 53., 26.)
            }
            u.mid(
                RELICS[j].0,
                x + 111.,
                y + 90.,
                20.,
                207.,
                if equipped {
                    MINT
                } else if owned {
                    TEXT
                } else {
                    MUTED
                },
            );
            if equipped {
                diamond(x + 22., y + 23., 8., MINT)
            }
            if u.hit(x, y, 222., 119.) {
                self.page = Relics(j)
            }
        }
        sep(194., 439., 892.);
        u.mid(RELICS[i].1, 640., 477., 21., 882., TEXT);
        let equipped = self.g.relics[i];
        let can = self.g.owns(i) && (equipped || self.g.equipped() < 2);
        let msg = if self.g.owns(i) {
            if equipped {
                "This relic is active.".to_string()
            } else if can {
                "Equip this relic to activate its effect.".to_string()
            } else {
                "Unequip another relic first.".to_string()
            }
        } else if i % 2 == 0 {
            format!("Capture {} to unlock this relic.", SITES[i / 2 * 7 + 6])
        } else {
            format!("Open the 15-star chest in {}.", REALM[i / 2])
        };
        u.mid(msg, 640., 518., 19., 870., MUTED);
        if u.btn(
            479.,
            551.,
            322.,
            50.,
            if equipped { "Unequip" } else { "Equip relic" },
            if can { 1 } else { 3 },
        ) && self.g.equip(i)
        {
            self.gift(
                u,
                if equipped {
                    "Relic removed"
                } else {
                    "Relic equipped"
                },
            )
        }
    }
    pub fn letters(&mut self, u: &Ui) {
        let g = &self.g;
        let (name, story, options, face) = DISPATCH[g.letter()];
        purse(u, g);
        if u.panel(816., 502., "City News") {
            self.back();
            return;
        }
        if g.played < g.due {
            u.icon(7, 640., 275., 98.);
            u.head("The messenger is on the way", 640., 373., 35., 718., SUN);
            u.mid(
                format!(
                    "Next request in {} of city time",
                    clock((g.due - g.played) as f32)
                ),
                640.,
                429.,
                21.,
                706.,
                TEXT,
            );
            if u.btn(510., 501., 260., 55., "Back", 1) {
                self.back()
            }
            return;
        }
        u.face(face, 277., 211., 121., SUN);
        u.head(name, 718., 219., 32., 557., SUN);
        u.wrap(story, 438., 268., 18., 560., TEXT, false);
        sep(273., 373., 734.);
        for j in 0..2 {
            let x = 271. + j as f32 * 381.;
            let (cost, reward) = self.g.deal(j);
            frame(x, 394., 355., 185., BOX, EDGE);
            u.txt("Cost", x + 28., 425., 18., MUTED);
            if cost == [0; 7] {
                u.mid("Free", x + 238., 425., 19., 157., MINT)
            } else {
                u.cost(&self.g, cost, x + 238., 425., 182., true)
            }
            u.txt("Reward", x + 28., 469., 18., MUTED);
            u.cost(&self.g, reward, x + 238., 469., 182., false);
            if u.btn(
                x + 20.,
                503.,
                315.,
                54.,
                options[j],
                if self.g.can(cost) { 2 } else { 3 },
            ) && self.g.decide(j)
            {
                self.back();
                self.gift(u, "Decision delivered. Rewards received!");
                return;
            }
        }
    }
    pub fn manage(&mut self, u: &Ui, page: Page) {
        let title = match page {
            Market => "Market • Trade",
            Train => "Barracks • Training",
            Study => "Academy • Research",
            Forge => "Forge • Weapons",
            Trips => "Guild • Expeditions",
            _ => "Kingdom Report",
        };
        purse(u, &self.g);
        if u.panel(990., 598., title) {
            self.back();
            return;
        }
        match page {
            Page::Report => {
                let g = &self.g;
                u.mid(
                    format!(
                        "House {}   •   {}   •   Sites captured: {}",
                        CLAN[g.clan],
                        GIFT[g.clan],
                        g.wins()
                    ),
                    640.,
                    156.,
                    20.,
                    881.,
                    MINT,
                );
                for i in 0..7 {
                    let y = 208. + i as f32 * 49.;
                    u.icon(i, 215., y, 37.);
                    u.txt(GOODS[i], 254., y, 20., TEXT);
                    u.txt(short(g.goods[i]), 421., y, 20., SUN);
                    let info = if i < 4 {
                        format!(
                            "+{:.1} / min   •   {} Lv. {}",
                            g.rate(i) * 60.,
                            BUILD[i + 1],
                            g.levels[i + 1]
                        )
                    } else {
                        [
                            "Train dragons at the Dragon Altar",
                            "Level up heroes in the Heroes menu",
                            "Upgrade weapons at the Forge",
                        ][i - 4]
                            .into()
                    };
                    u.txt(info, 614., y, 18., MUTED);
                    rect(192., y + 23., 889., 1., EDGE);
                }
                u.mid(format!("Council: production +{:.0}%  •  attack +{:.1}%     /     Up to 8 hours of offline production",g.votes(1)*12.,g.votes(2)*4.5),640.,557.,18.,846.,MUTED);
                if u.btn(277., 586., 335., 46., "Market", 0) {
                    self.open(Market)
                }
                if u.btn(655., 586., 335., 46., "Guild expeditions", 2) {
                    self.open(Trips)
                }
            }
            Study => {
                for i in 0..6 {
                    let x = 175. + (i % 2) as f32 * 469.;
                    let y = 141. + (i / 2) as f32 * 138.;
                    let w = Work::Study(i);
                    let (cost, t) = self.g.offer(w);
                    let why = self.g.reason(w);
                    frame(x, y, 456., 127., BOX, EDGE);
                    u.icon([0, 8, 10, 11, 17, 24][i], x + 33., y + 34., 41.);
                    u.txt(
                        format!("{}   Lv. {}", SCIENCE[i], self.g.research[i]),
                        x + 65.,
                        y + 23.,
                        20.,
                        TEXT,
                    );
                    u.fit(BONUS[i], x + 65., y + 52., 17., 231., MINT);
                    u.cost(&self.g, cost, x + 151., y + 92., 278., true);
                    u.mid(clock(t), x + 376., y + 37., 18., 125., SUN);
                    if u.btn(
                        x + 300.,
                        y + 69.,
                        143.,
                        41.,
                        why.unwrap_or("Research"),
                        if why.is_none() { 1 } else { 3 },
                    ) {
                        self.work(u, w)
                    }
                }
                progress(
                    u,
                    &self.g,
                    2,
                    "Bonuses apply per level. Upgrade the Academy to continue your studies.",
                );
            }
            Market => {
                u.txt("Amount per trade", 191., 175., 20., TEXT);
                for (i, v) in [100, 500, 1000].into_iter().enumerate() {
                    if u.btn(
                        595. + i as f32 * 167.,
                        153.,
                        151.,
                        45.,
                        short(v),
                        if self.trade_n == v { 2 } else { 0 },
                    ) {
                        self.trade_n = v
                    }
                }
                for i in 0..3 {
                    let y = 224. + i as f32 * 105.;
                    frame(184., y, 911., 91., BOX, EDGE);
                    u.icon(i, 228., y + 44., 52.);
                    u.txt(GOODS[i], 276., y + 28., 22., TEXT);
                    u.txt(
                        format!("In stock: {}", short(self.g.goods[i])),
                        276.,
                        y + 59.,
                        18.,
                        MUTED,
                    );
                    for j in 0..2 {
                        let x = 519. + j as f32 * 279.;
                        let n = self.trade_n;
                        let mut cost = [0; 7];
                        let mut gain = [0; 7];
                        let price = if j == 0 { n * 2 } else { n / 2 };
                        if j == 0 {
                            cost[3] = price;
                            gain[i] = n
                        } else {
                            cost[i] = n;
                            gain[3] = price
                        }
                        if u.btn(
                            x,
                            y + 19.,
                            263.,
                            52.,
                            format!(
                                "{}   •   {} gold",
                                if j == 0 { "Buy" } else { "Sell" },
                                short(price)
                            ),
                            if !self.g.can(cost) {
                                3
                            } else if j == 0 {
                                1
                            } else {
                                2
                            },
                        ) && self.g.pay(cost)
                        {
                            self.g.add(gain);
                            self.gift(
                                u,
                                format!(
                                    "{} {} {}",
                                    short(n),
                                    GOODS[i],
                                    if j == 0 { "purchased" } else { "sold" }
                                ),
                            )
                        }
                    }
                }
                u.mid(
                    "Prices include the cost of transporting goods.",
                    640.,
                    588.,
                    19.,
                    821.,
                    MUTED,
                );
            }
            Train | Forge | Trips => {
                if page == Train {
                    u.txt("Troop count", 187., 167., 20., TEXT);
                    for (i, n) in [10, 20, 50, 100].into_iter().enumerate() {
                        if u.btn(
                            545. + i as f32 * 141.,
                            145.,
                            125.,
                            43.,
                            n.to_string(),
                            if self.train_n == n { 2 } else { 0 },
                        ) {
                            self.train_n = n
                        }
                    }
                } else {
                    u.mid(if page==Forge{"Each weapon level adds 10.7% base power to all squads of that type."}else{"Explorers bring back treasure automatically. Send one expedition at a time."},640.,167.,19.,898.,MUTED)
                }
                for i in 0..3 {
                    let x = 177. + i as f32 * 312.;
                    frame(x, 205., 299., 341., BOX, EDGE);
                    if page == Trips {
                        u.icon(4 + i, x + 150., 260., 73.);
                    } else {
                        u.sprite(&u.soldiers, i, 3, 4, x + 104., 213., 94., 89., false, WHITE)
                    }
                    let (cost, t, work) = match page {
                        Train => {
                            let w = Work::Train(i, self.train_n);
                            let (p, t) = self.g.offer(w);
                            (p, t, Some(w))
                        }
                        Trips => {
                            let w = Work::Travel(i);
                            let (p, t) = self.g.offer(w);
                            (p, t, Some(w))
                        }
                        _ => (self.g.gear_cost(i), 0., None),
                    };
                    u.head(
                        if page == Trips { TRIPS[i] } else { CLASS[i] },
                        x + 149.,
                        318.,
                        27.,
                        265.,
                        TEXT,
                    );
                    let detail = match page {
                        Train => format!(
                            "{} ready   •   {} / squad",
                            short(self.g.units[i]),
                            self.g.capacity()
                        ),
                        Trips => format!("Main reward: {} {}", self.g.trip(i)[4 + i], GOODS[i + 4]),
                        _ => format!(
                            "Lv. {}  •  +{:.1}% power",
                            self.g.gear[i],
                            self.g.gear[i] as f32 * 10.7
                        ),
                    };
                    u.mid(detail, x + 149., 353., 18., 271., MINT);
                    u.mid(
                        if page == Forge {
                            format!("Forge cap: Lv. {}", self.g.levels[8])
                        } else {
                            format!("Duration  {}", clock(t))
                        },
                        x + 149.,
                        385.,
                        17.,
                        251.,
                        MUTED,
                    );
                    u.cost(&self.g, cost, x + 149., 424., 268., true);
                    let blocked = if let Some(w) = work {
                        self.g.reason(w)
                    } else if self.g.gear[i] >= self.g.levels[8] {
                        Some(if self.g.gear[i] == MAX {
                            "Max level"
                        } else {
                            "Upgrade the Forge"
                        })
                    } else if !self.g.can(cost) {
                        Some("Need resources")
                    } else {
                        None
                    };
                    if u.btn(
                        x + 20.,
                        466.,
                        258.,
                        53.,
                        blocked.unwrap_or(match page {
                            Train => "Train",
                            Trips => "Set out",
                            _ => "Forge",
                        }),
                        if blocked.is_none() { 1 } else { 3 },
                    ) {
                        if let Some(w) = work {
                            self.work(u, w)
                        } else if self.g.pay(cost) {
                            self.g.gear[i] += 1;
                            self.gift(u, format!("{} weapons upgraded", CLASS[i]))
                        }
                    }
                }
                if page == Forge {
                    u.mid(
                        "Earn steel from expeditions, missions and victories on the map.",
                        640.,
                        598.,
                        18.,
                        861.,
                        MUTED,
                    )
                } else {
                    progress(
                        u,
                        &self.g,
                        if page == Trips { 3 } else { 1 },
                        if page == Trips {
                            "Upgrade the Guild for larger rewards. All expeditions bring back wood and stone."
                        } else {
                            "Infantry beats cavalry, cavalry beats archers, and archers beat infantry."
                        },
                    )
                }
            }
            _ => unreachable!(),
        }
    }
    pub fn heroes(&mut self, u: &Ui, i: usize) {
        purse(u, &self.g);
        if u.panel(1010., 604., "Heroes") {
            self.back();
            return;
        }
        for j in 0..9 {
            let x = 169. + (j % 3) as f32 * 147.;
            let y = 140. + (j / 3) as f32 * 165.;
            let locked = self.g.wins() < UNLOCK[j];
            let hover = u.over(x, y, 137., 152.);
            frame(
                x,
                y,
                137.,
                152.,
                if i == j || hover { BOX } else { INK },
                if i == j { SUN } else { EDGE },
            );
            u.face(
                j,
                x + 24.,
                y + 14.,
                88.,
                if self.g.team.contains(&j) { MINT } else { EDGE },
            );
            if locked {
                rect(x + 24., y + 14., 88., 88., alpha(INK, 0.72));
                u.icon(22, x + 68., y + 59., 44.)
            }
            u.mid(HERO[j], x + 68., y + 121., 19., 119., TEXT);
            if !locked {
                u.mid(
                    format!("Lv. {}", self.g.heroes[j]),
                    x + 68.,
                    y + 140.,
                    14.,
                    100.,
                    MUTED,
                )
            }
            if u.hit(x, y, 137., 152.) {
                self.page = Heroes(j)
            }
        }
        let g = &self.g;
        let l = g.heroes[i];
        let locked = g.wins() < UNLOCK[i];
        let cost = g.hero_cost(i);
        u.face(i, 666., 157., 130., SUN);
        u.head(HERO[i], 951., 181., 40., 250., SUN);
        u.mid(TITLE[i], 951., 226., 22., 242., TEXT);
        u.mid(CLASS[i % 3], 951., 265., 19., 242., MINT);
        sep(646., 311., 458.);
        u.mid(
            format!(
                "Lv. {l} / {}    •    Base power +{:.1}%",
                g.hero_max(),
                (l - 1) as f32 * 8.1
            ),
            875.,
            342.,
            18.,
            450.,
            TEXT,
        );
        u.head(SKILL[i], 875., 389., 28., 430., SUN);
        u.wrap(EFFECT[i], 875., 425., 19., 423., MUTED, true);
        if locked {
            u.mid(
                format!("Capture {} sites to recruit this hero", UNLOCK[i]),
                875.,
                528.,
                20.,
                445.,
                TEXT,
            );
            bar(
                685.,
                568.,
                380.,
                14.,
                g.wins() as f32 / UNLOCK[i] as f32,
                MINT,
            );
            u.mid(
                format!("{} / {}", g.wins(), UNLOCK[i]),
                875.,
                605.,
                18.,
                435.,
                MINT,
            );
        } else {
            u.cost(g, cost, 875., 517., 410., true);
            let capped = l >= g.hero_max();
            let enabled = !capped && g.can(cost);
            if u.btn(
                655.,
                557.,
                272.,
                53.,
                if capped {
                    if g.levels[0] == MAX {
                        "Max level"
                    } else {
                        "Upgrade the Palace"
                    }
                } else if enabled {
                    "Level up"
                } else {
                    "Need resources"
                },
                if enabled { 1 } else { 3 },
            ) && self.g.pay(cost)
            {
                self.g.heroes[i] += 1;
                self.gift(u, format!("{} reached Lv. {}", HERO[i], l + 1))
            }
            if u.btn(942., 557., 156., 53., "Legion", 2) {
                self.open(Formation(0))
            }
        }
    }
    pub fn formation(&mut self, u: &Ui, i: usize) {
        if u.panel(
            1020.,
            600.,
            format!("Legion   •   {} power", short(power(&self.g))),
        ) {
            self.back();
            return;
        }
        u.mid("1. Choose a row", 397., 155., 21., 450., SUN);
        u.mid("2. Replace a hero or swap rows", 891., 155., 21., 445., SUN);
        for j in 0..3 {
            let x = 164.;
            let y = 190. + j as f32 * 111.;
            let s = ally(&self.g, j);
            frame(
                x,
                y,
                451.,
                101.,
                if j == i { BOX } else { INK },
                if i == j { SUN } else { EDGE },
            );
            u.face(s.id, x + 15., y + 15., 71., RIM);
            u.txt(
                format!("{}. {}   Lv. {}", j + 1, HERO[s.id], self.g.heroes[s.id]),
                x + 104.,
                y + 29.,
                21.,
                TEXT,
            );
            u.icon(17 + s.kind, x + 119., y + 67., 32.);
            u.txt(
                format!("{}  •  {} / {}", CLASS[s.kind], s.count, self.g.capacity()),
                x + 143.,
                y + 66.,
                17.,
                if s.count == self.g.capacity() {
                    MINT
                } else {
                    SUN
                },
            );
            u.mid(short(s.power()), x + 396., y + 28., 18., 95., SUN);
            if u.hit(x, y, 451., 101.) {
                self.page = Formation(j)
            }
        }
        for j in 0..9 {
            let x = 662. + (j % 3) as f32 * 147.;
            let y = 190. + (j / 3) as f32 * 111.;
            let locked = self.g.wins() < UNLOCK[j];
            let assigned = self.g.team.iter().position(|&n| n == j);
            frame(
                x,
                y,
                140.,
                101.,
                if u.over(x, y, 140., 101.) { BOX } else { INK },
                if assigned == Some(i) { SUN } else { EDGE },
            );
            u.face(j, x + 12., y + 13., 53., EDGE);
            u.icon(17 + j % 3, x + 102., y + 40., 38.);
            u.mid(HERO[j], x + 70., y + 83., 17., 110., TEXT);
            if locked {
                rect(x + 4., y + 4., 132., 93., alpha(INK, 0.76));
                u.icon(22, x + 70., y + 48., 41.)
            } else if let Some(n) = assigned {
                draw_circle(x + 15., y + 14., 12., BOX);
                u.mid((n + 1).to_string(), x + 15., y + 13., 16., 21., SUN)
            }
            if u.hit(x, y, 140., 101.) {
                if locked {
                    self.tell(format!("Capture {} sites to unlock", UNLOCK[j]))
                } else {
                    if let Some(other) = assigned {
                        self.g.team.swap(i, other)
                    } else {
                        self.g.team[i] = j
                    }
                    self.gift(u, "Formation updated")
                }
            }
        }
        u.mid(
            "Squads of the same type share your troop reserves. Changes are saved automatically.",
            640.,
            539.,
            18.,
            910.,
            MUTED,
        );
        if u.btn(171., 577., 273., 51., "Train troops", 0) {
            self.open(Train)
        }
        if u.btn(496., 577., 272., 51., "View heroes", 0) {
            self.open(Heroes(self.g.team[i]))
        }
        if u.btn(817., 577., 279., 51., "Done", 1) {
            self.back()
        }
    }
    pub fn dragons(&mut self, u: &Ui, i: usize) {
        purse(u, &self.g);
        if u.panel(916., 584., "Sky Guardians") {
            self.back();
            return;
        }
        for j in 0..3 {
            let x = 221. + j as f32 * 284.;
            let y = 156.;
            let locked = self.g.clan != j && self.g.wins() < [6, 10, 8][j];
            let active = self.g.pet == j;
            frame(
                x,
                y,
                270.,
                200.,
                if j == i { BOX } else { INK },
                if j == i { SUN } else { EDGE },
            );
            u.dragon(j, x + 135., y + 76., 2.05);
            u.head(DRAGON[j], x + 135., y + 143., 30., 219., TEXT);
            u.mid(
                if locked {
                    "Locked".into()
                } else {
                    format!(
                        "{}Lv. {}",
                        if active { "Active   •   " } else { "" },
                        self.g.dragon[j]
                    )
                },
                x + 135.,
                y + 177.,
                18.,
                250.,
                if active { MINT } else { MUTED },
            );
            if u.hit(x, y, 270., 200.) {
                self.page = Dragons(j)
            }
        }
        let l = self.g.dragon[i];
        let need = [6, 10, 8][i];
        let locked = self.g.clan != i && self.g.wins() < need;
        let max = self.g.levels[7] * 2;
        u.mid(BREATH[i], 640., 397., 20., 797., TEXT);
        u.mid(
            format!(
                "Altar Lv. {}   •   Dragon cap Lv. {max}   •   Magic +{:.0}%",
                self.g.levels[7],
                ((1. + (l - 1) as f32 * 0.115).sqrt() - 1.) * 100.
            ),
            640.,
            440.,
            18.,
            801.,
            MINT,
        );
        if locked {
            u.icon(22, 640., 509., 60.);
            u.mid(
                format!("Capture {need} sites to awaken {}", DRAGON[i]),
                640.,
                570.,
                21.,
                770.,
                SUN,
            )
        } else {
            let cost = self.g.pet_cost(i);
            u.cost(&self.g, cost, 640., 498., 470., true);
            let enabled = l < max && self.g.can(cost);
            if u.btn(
                320.,
                553.,
                304.,
                54.,
                if self.g.pet == i {
                    "On duty"
                } else {
                    "Choose guardian"
                },
                if self.g.pet == i { 3 } else { 2 },
            ) {
                self.g.pet = i;
                self.gift(u, "Your new guardian is ready for battle")
            }
            if u.btn(
                655.,
                553.,
                303.,
                54.,
                if l >= max {
                    if l >= 20 {
                        "Max level"
                    } else {
                        "Upgrade the Dragon Altar"
                    }
                } else if enabled {
                    "Level up"
                } else {
                    "Need resources"
                },
                if enabled { 1 } else { 3 },
            ) && self.g.pay(cost)
            {
                self.g.dragon[i] += 1;
                self.gift(u, format!("{} grew stronger!", DRAGON[i]))
            }
        }
    }
    pub fn goals(&mut self, u: &Ui, index: usize) {
        if u.panel(1056., 612., "Royal Missions") {
            self.back();
            return;
        }
        for i in index * 6..index * 6 + 6 {
            let y = 131. + (i % 6) as f32 * 73.;
            let (name, n, t, reward) = self.g.mission(i);
            let done = self.g.claimed[i];
            let ok = self.g.ready(i);
            frame(
                140.,
                y,
                1001.,
                65.,
                if done { PANEL } else { BOX },
                if ok { SUN } else { EDGE },
            );
            u.fit(
                name,
                157.,
                y + 20.,
                18.,
                315.,
                if done { MUTED } else { TEXT },
            );
            bar(157., y + 40., 219., 10., n as f32 / t as f32, MINT);
            u.mid(
                format!("{} / {t}", n.min(t)),
                428.,
                y + 44.,
                16.,
                83.,
                MUTED,
            );
            u.cost(&self.g, reward, 741., y + 32., 501., false);
            if u.btn(
                1000.,
                y + 12.,
                126.,
                41.,
                if done {
                    "Claimed"
                } else if ok {
                    "Claim"
                } else {
                    "In progress"
                },
                if ok { 1 } else { 3 },
            ) {
                self.g.add(reward);
                self.g.claimed[i] = true;
                self.gift(u, "Mission reward claimed")
            }
        }
        if u.btn(
            157.,
            584.,
            170.,
            49.,
            "Previous",
            if index == 0 { 3 } else { 0 },
        ) {
            self.page = Goals(index - 1)
        }
        u.mid(
            format!(
                "Page {} / 3      •      {} of 18 claimed",
                index + 1,
                self.g.claimed.iter().filter(|&&v| v).count()
            ),
            640.,
            607.,
            18.,
            576.,
            MUTED,
        );
        if u.btn(
            949.,
            584.,
            171.,
            49.,
            "Next",
            if index == 2 { 3 } else { 0 },
        ) {
            self.page = Goals(index + 1)
        }
    }
}
