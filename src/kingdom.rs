use super::*;
use crate::home::{birds, sparks};
const CITY: [(i32, i32); 10] = [
    (318, 153),
    (113, 164),
    (65, 248),
    (516, 149),
    (438, 230),
    (213, 229),
    (210, 127),
    (320, 285),
    (556, 249),
    (478, 286),
];
const REGIONS: [[(i32, i32); 7]; 4] = [
    [
        (91, 192),
        (196, 119),
        (207, 246),
        (313, 177),
        (405, 249),
        (434, 117),
        (548, 185),
    ],
    [
        (79, 231),
        (135, 132),
        (193, 251),
        (265, 165),
        (369, 244),
        (402, 125),
        (536, 208),
    ],
    [
        (551, 212),
        (438, 257),
        (465, 123),
        (328, 190),
        (207, 124),
        (197, 251),
        (81, 184),
    ],
    [
        (72, 157),
        (173, 111),
        (154, 240),
        (277, 191),
        (381, 118),
        (418, 248),
        (538, 172),
    ],
];
const ROUTES: [(usize, usize); 8] = [
    (0, 1),
    (0, 2),
    (1, 3),
    (2, 3),
    (3, 4),
    (3, 5),
    (4, 6),
    (5, 6),
];
impl App {
    pub fn hud(&mut self, u: &Ui) {
        rect(0., 0., 1280., 72., alpha(INK, 0.95));
        rect(0., 71., 1280., 2., RIM);
        rect(0., 73., 1280., 3., alpha(INK, 0.45));
        u.pic(&u.crest, 14., 5., 62., 62.);
        u.fit(&self.g.city, 85., 20., 23., 173., TEXT);
        u.icon(11, 96., 50., 26.);
        u.fit(
            format!("{}   •   Lv. {}", short(power(&self.g)), self.g.levels[0]),
            114.,
            49.,
            17.,
            150.,
            SUN,
        );
        if u.hit(10., 4., 252., 64.) {
            self.open(Report)
        }
        for i in 0..5 {
            let x = 274. + i as f32 * 140.;
            let hover = u.over(x, 11., 132., 50.);
            frame(x, 13., 132., 46., PANEL, if hover { SUN } else { EDGE });
            u.icon(i, x + 24., 35., 37.);
            u.mid(short(self.g.goods[i]), x + 86., 35., 20., 79., TEXT);
            if u.hit(x, 11., 132., 50.) {
                self.open(Report)
            }
        }
        if u.btn(
            984.,
            13.,
            85.,
            45.,
            format!("{}x  >>", [1, 2, 5][self.speed]),
            if self.speed > 0 { 2 } else { 0 },
        ) {
            self.speed = (self.speed + 1) % 3;
            self.tell(format!("City speed: {}x", [1, 2, 5][self.speed]))
        }
        for (i, ic) in [16, 15].into_iter().enumerate() {
            let x = 1101. + i as f32 * 78.;
            if u.btn(x, 10., 66., 50., "", 0) {
                self.open(if i == 0 { Guide(0) } else { Options })
            }
            u.icon(ic, x + 33., 35., 34.)
        }
        rect(0., 632., 1280., 88., alpha(INK, 0.96));
        rect(0., 632., 1280., 2., RIM);
        let map = self.page == Map || self.stack.contains(&Map);
        for (i, label) in ["City", "Map", "Heroes", "Legion", "Dragons", "Missions"]
            .iter()
            .enumerate()
        {
            let x = 18. + i as f32 * 209.;
            let focus = u.over(x, 638., 199., 74.);
            let selected = if map { i == 1 } else { i == 0 };
            if selected || focus {
                frame(
                    x,
                    641.,
                    199.,
                    70.,
                    if selected { c(0x22465d) } else { BOX },
                    if selected { SUN } else { EDGE },
                )
            } else {
                rect(x + 202., 653., 1., 43., EDGE)
            }
            u.icon(8 + i, x + 42., 674., 49.);
            u.mid(
                label,
                x + 124.,
                674.,
                22.,
                117.,
                if selected { SUN } else { TEXT },
            );
            if i == 5 && (0..18).any(|n| self.g.ready(n)) {
                draw_circle(x + 60., 654., 10., c(0xdb4531));
                u.mid("!", x + 60., 653., 16., 16., TEXT)
            }
            if u.hit(x, 638., 199., 74.) {
                self.nav(i)
            }
        }
    }
    pub fn city(&mut self, u: &Ui) {
        let t = (self.g.played % 720.) as f32;
        let night = if u.reduce {
            0.
        } else {
            ((t - 330.) / 105.)
                .clamp(0., 1.)
                .min(((720. - t) / 105.).clamp(0., 1.))
        };
        let dusk = 1. - (night * 2. - 1.).abs();
        let light = Color::new(
            1. - night * 0.59,
            1. - night * 0.48 - dusk * 0.08,
            1. - night * 0.21 - dusk * 0.23,
            1.,
        );
        u.sprite(&u.valley, 0, 1, 1, 0., 0., 1280., 720., false, light);
        if night > 0. {
            rect(0., 70., 1280., 562., alpha(c(0x1d1643), night * 0.22));
            sparks(u, 18., 91., 1235., 530., 90, alpha(SUN, night));
            for j in 0..62 {
                let x = (j * 169 % 1262) as f32;
                let y = 76. + (j * 23 % 41) as f32;
                diamond(
                    x,
                    y,
                    if j % 7 == 0 { 2.5 } else { 1. },
                    alpha(WHITE, night * (0.65 + 0.32 * (u.t + j as f32).sin())),
                )
            }
        }
        birds(u, 671., 86., 0.49);
        // Workers walk along the painted roads.
        for (i, (x, y, dx, dy)) in [
            (445., 370., -186., 23.),
            (636., 315., -1., 133.),
            (777., 320., 130., -15.),
            (896., 326., 0., 103.),
            (522., 461., 140., -4.),
            (326., 390., -136., 12.),
            (753., 454., 110., 4.),
        ]
        .into_iter()
        .enumerate()
        {
            let phase = u.t * 0.44 + i as f32;
            let t = 0.5 + phase.sin() * 0.47;
            let x = x + t * dx;
            let y = y + t * dy;
            draw_ellipse(x, y, 9., 3., 0., alpha(INK, 0.38));
            u.sprite(
                &u.soldiers,
                if (u.t * 4.) as i32 % 2 == 0 { 1 } else { 7 },
                3,
                4,
                x - 11.,
                y - 21.,
                23.,
                22.,
                phase.cos() * dx < 0.,
                if i % 2 == 0 { WHITE } else { SUN },
            );
        }
        for i in 0..10 {
            let (x, y) = CITY[i];
            let (x, y) = (x as f32 * 2., y as f32 * 2.);
            let l = self.g.levels[i];
            let size = if i == 0 { 256. } else { 277. };
            let h = match i {
                0 => 205.,
                6 | 7 => 141.,
                _ => 108.,
            };
            let w = match i {
                0 => 206.,
                2 => 190.,
                _ => 155.,
            };
            let hover = u.over(x - w / 2., y - h, w, h + 47.);
            if hover {
                draw_ellipse(x, y - 1., w * 0.56, 22., 0., alpha(SUN, 0.58));
                draw_ellipse_lines(x, y - 1., w * 0.56, 22., 0., 3., TEXT)
            }
            let lift = if hover && !u.reduce { 4. } else { 0. };
            u.sprite(
                &u.buildings,
                i + 10
                    * if l >= 7 {
                        2
                    } else if l >= 3 {
                        1
                    } else {
                        0
                    },
                5,
                6,
                x - size / 2.,
                y - size * 117. / 128. - lift,
                size,
                size,
                false,
                if hover { WHITE } else { light },
            );
            if night > 0.02 {
                let windows: &[(f32, f32)] = match i {
                    0 => &[
                        (-82., -30.),
                        (-54., -47.),
                        (-34., -48.),
                        (40., -48.),
                        (74., -32.),
                        (-2., -45.),
                        (-8., -130.),
                    ],
                    1 => &[(-18., -21.), (43., -31.)],
                    2 => &[(24., -45.)],
                    3 => &[(-16., -27.), (16., -27.)],
                    4 => &[(-32., -25.), (22., -27.)],
                    5 => &[(0., -32.), (-46., -25.), (43., -26.)],
                    6 => &[(23., -72.), (-26., -33.)],
                    7 => &[(-57., -86.), (57., -86.), (0., -23.)],
                    8 => &[(0., -18.)],
                    _ => &[(-28., -36.), (31., -36.)],
                };
                for &(dx, dy) in windows {
                    let px = x + dx;
                    let py = y + dy - lift;
                    let aura = (u.t * 3.4 + dx).sin() * 2.;
                    for r in 1..=6 {
                        draw_circle(
                            px,
                            py,
                            r as f32 * 3.9 + aura,
                            alpha(c(0xff9e30), 0.068 * night),
                        )
                    }
                    rect(px - 2., py - 3., 4., 7., alpha(c(0xffeb8e), night));
                }
            }
            match i {
                1 => {
                    let x = x - 18.;
                    let y = y - 68. - lift;
                    for k in 0..4 {
                        let d =
                            Vec2::from_angle(u.t * 0.89 + k as f32 * std::f32::consts::FRAC_PI_2);
                        let o = vec2(x, y);
                        let v = o + d * 46.;
                        let w = d.perp() * 9.;
                        draw_line(x, y, v.x, v.y, 4., INK);
                        draw_triangle(o + d * 11., v, v + w, c(0xffedbf));
                        draw_triangle(o + d * 11., o + d * 13. + w, v + w, c(0xe2a747))
                    }
                    draw_circle(x, y, 6., c(0x5d362e));
                    draw_circle(x, y, 3., SUN)
                }
                6 => sparks(u, x + 5., y - 168., 48., 63., 12, LILAC),
                7 => {
                    u.dragon(self.g.pet, x, y - 87. - lift, 1.77);
                    sparks(u, x - 55., y - 88., 102., 78., 16, SUN)
                }
                8 => {
                    for n in 0..6 {
                        let t = (u.t * 0.61 + n as f32 / 6.) % 1.;
                        draw_circle(
                            x + 22. + t * 23.,
                            y - 115. - t * 59. - lift,
                            5. + t * 8.,
                            alpha(TEXT, 0.55 * (1. - t)),
                        )
                    }
                }
                _ => {}
            }
            let job = self.g.job(Work::Build(i));
            let edge = if hover {
                TEXT
            } else if job.is_some() {
                MINT
            } else {
                RIM
            };
            let len = if i == 2 { 190. } else { 155. };
            frame(x - len / 2., y + 7., len, 36., alpha(INK, 0.95), edge);
            u.mid(BUILD[i], x - 15., y + 24., 17., len - 44., TEXT);
            rect(x + len / 2. - 34., y + 14., 1., 21., EDGE);
            u.mid(l.to_string(), x + len / 2. - 18., y + 24., 17., 29., SUN);
            if let Some(j) = job {
                frame(x - 63., y - 64., 126., 45., INK, MINT);
                u.mid(clock(j.left), x, y - 48., 17., 112., TEXT);
                bar(x - 52., y - 35., 104., 8., 1. - j.left / j.total, MINT)
            } else if l < self.g.levels[0] && self.g.reason(Work::Build(i)).is_none() {
                u.icon(30, x + len / 2. - 2., y + 4., 25.)
            }
            if u.hit(x - w / 2., y - h, w, h + 47.) {
                self.open(Building(i))
            }
        }
        if let Some(i) = self.g.objective() {
            let (name, v, n, _) = self.g.mission(i);
            let ok = v >= n;
            frame(
                15.,
                90.,
                301.,
                71.,
                alpha(INK, 0.92),
                if ok { SUN } else { EDGE },
            );
            u.icon(if ok { 14 } else { 13 }, 47., 125., 44.);
            u.txt(
                if ok { "Claim reward" } else { "Royal mission" },
                81.,
                110.,
                16.,
                SUN,
            );
            u.fit(name, 81., 137., 17., 221., TEXT);
            if u.hit(15., 90., 301., 71.) {
                self.open(Goals(i / 6))
            }
        }
        if u.btn(954., 91., 147., 50., "      Relics", 0) {
            self.open(Relics(0))
        }
        u.icon(20, 981., 116., 32.);
        if u.btn(
            1111.,
            91.,
            151.,
            50.,
            "      News",
            if self.g.played >= self.g.due { 1 } else { 0 },
        ) {
            self.open(Letters)
        }
        u.icon(13, 1141., 116., 36.);
        let mut n = 0.;
        for j in self.g.jobs.clone() {
            if j.work.group() == 0 {
                continue;
            }
            let y = 152.;
            let x = 1092. - n * 176.;
            frame(x, y, 170., 37., PANEL, MINT);
            u.fit(j.work.name(), x + 9., y + 18., 16., 98., TEXT);
            u.txt(clock(j.left), x + 115., y + 18., 15., MINT);
            if u.hit(x, y, 170., 37.) {
                self.open(match j.work.group() {
                    1 => Train,
                    2 => Study,
                    _ => Trips,
                })
            }
            n += 1.
        }
    }
    pub fn world(&mut self, u: &Ui) {
        let z = self.zone;
        let nodes = REGIONS[z];
        u.bg(&u.maps[z]);
        if self.g.dusk {
            rect(0., 70., 1280., 564., alpha(c(0x291237), 0.46));
            sparks(u, 0., 110., 1280., 500., 82, LILAC)
        }
        for (a, b) in ROUTES {
            let (x, y) = nodes[a];
            let (dx, dy) = nodes[b];
            let done = self.g.record()[z * 7 + a] > 0;
            for j in 2..13 {
                let t = j as f32 / 14.;
                let p = (x as f32 + (dx - x) as f32 * t) * 2.;
                let q = (y as f32 + (dy - y) as f32 * t) * 2.;
                draw_circle(p, q, 4.5, alpha(INK, 0.74));
                draw_circle(p, q, 2.75, if done { SUN } else { MUTED })
            }
        }
        for i in 0..7 {
            let n = z * 7 + i;
            let (x, y) = nodes[i];
            let (x, y) = (x as f32 * 2., y as f32 * 2.);
            let open = self.g.open(n);
            let stars = self.g.record()[n];
            let hot = u.over(x - 97., y - 87., 194., 147.);
            let color = if stars > 0 {
                MINT
            } else if open {
                SUN
            } else {
                MUTED
            };
            if hot || open && stars == 0 {
                let r = 31. + (u.t * 3.).sin() * 3.;
                draw_circle_lines(x, y - 26., r, 4., color)
            }
            draw_circle(x, y - 26., 26., INK);
            draw_circle_lines(x, y - 26., 25., 4., color);
            if !open {
                u.icon(22, x, y - 26., 30.)
            } else if i == 6 {
                u.icon(21, x, y - 26., 31.)
            } else {
                u.mid(format!("{}-{}", z + 1, i + 1), x, y - 26., 19., 44., color)
            }
            frame(
                x - 95.,
                y + 5.,
                190.,
                if stars > 0 { 58. } else { 36. },
                INK,
                if hot { TEXT } else { color },
            );
            u.mid(
                SITES[n],
                x,
                y + 22.,
                18.,
                177.,
                if open { TEXT } else { MUTED },
            );
            if stars > 0 {
                u.stars(stars, x, y + 49., 21.);
                u.icon(25, x + 35., y - 42., 31.)
            } else if open && self.g.next() == n {
                let dy = (u.t * 4.).sin() * 4.;
                for (h, col) in [(0., INK), (-4., SUN)] {
                    let y = y - 65. + dy + h;
                    draw_triangle(
                        vec2(x, y),
                        vec2(x - 12., y - 12.),
                        vec2(x + 12., y - 12.),
                        col,
                    )
                }
            }
            if u.hit(x - 97., y - 87., 194., 147.) {
                if open {
                    self.open(Brief(if self.g.dusk {
                        Field::Eclipse(n)
                    } else {
                        Field::Site(n)
                    }))
                } else {
                    self.tell(if i == 6 {
                        "Clear both paths to the keep first"
                    } else if !self.g.open(z * 7) {
                        "Take the keep on the previous island first"
                    } else {
                        "Win the previous battle to open this route"
                    })
                }
            }
        }
        frame(408., 83., 464., 57., INK, RIM);
        u.head(
            format!(
                "{}  •  {}",
                if self.g.dusk {
                    "Eclipse"
                } else {
                    ["I", "II", "III", "IV"][z]
                },
                REALM[z]
            ),
            640.,
            109.,
            29.,
            350.,
            SUN,
        );
        if u.btn(415., 90., 43., 42., "<", 0) {
            self.zone = (z + 3) % 4
        }
        if u.btn(822., 90., 43., 42., ">", 0) {
            self.zone = (z + 1) % 4
        }
        let got = self.g.stars(z);
        let claimable = got >= 15 && !self.g.chests[z] && !self.g.dusk;
        if u.btn(
            26.,
            92.,
            201.,
            54.,
            "",
            if self.g.dusk {
                3
            } else if claimable {
                1
            } else {
                0
            },
        ) {
            self.open(Treasure(z))
        }
        u.icon(if self.g.dusk { 20 } else { 14 }, 54., 118., 37.);
        u.mid(
            format!("{got} / 21 stars"),
            146.,
            118.,
            19.,
            137.,
            if claimable { INK } else { TEXT },
        );
        if self.g.stars[27] > 0 {
            if u.btn(
                19.,
                552.,
                263.,
                56.,
                if self.g.dusk {
                    "Back to campaign"
                } else {
                    "Eclipse Mode"
                },
                if self.g.dusk { 0 } else { 4 },
            ) {
                self.g.dusk = !self.g.dusk;
                self.zone = self.g.next() / 7;
                self.tell(if self.g.dusk {
                    "Eclipse • 28 elite battles with triple loot"
                } else {
                    "Story campaign"
                })
            }
            if self.g.dusk {
                frame(928., 556., 325., 50., INK, LILAC);
                u.mid(
                    format!(
                        "{}   •   {} / 84",
                        if self.g.trials[27] > 0 {
                            "Guardian of Dawn"
                        } else {
                            "Eclipse stars"
                        },
                        self.g.trials.iter().sum::<u8>()
                    ),
                    1090.,
                    580.,
                    19.,
                    301.,
                    LILAC,
                )
            }
        }
        if u.btn(
            1027.,
            91.,
            224.,
            53.,
            format!("       Tower • {}", self.g.floor + 1),
            2,
        ) {
            self.open(Brief(Field::Tower(self.g.floor + 1)))
        }
        u.icon(21, 1059., 116., 34.);
        if !self.g.dusk
            && self.g.stars[z * 7 + 6] > 0
            && self.g.choice[z] == 0
            && u.btn(504., 556., 272., 50., "Royal council", 1)
        {
            self.open(Council(z))
        }
    }
    pub fn reward(&mut self, u: &Ui, i: usize, page: Page) {
        if page == Treasure(i) {
            if u.panel(676., 362., REALM[i]) {
                self.back();
                return;
            }
            let n = self.g.stars(i);
            let reward = [900, 900, 900, 1200, 30, 45, 35].map(|n| n * (i as u32 + 1));
            u.icon(14, 640., 285., 70.);
            u.mid(
                format!("Island chest   •   {n} / 15 stars"),
                640.,
                345.,
                22.,
                610.,
                TEXT,
            );
            u.cost(&self.g, reward, 640., 398., 620., false);
            let ready = n >= 15 && !self.g.chests[i];
            if u.btn(
                496.,
                457.,
                288.,
                51.,
                if self.g.chests[i] {
                    "Already claimed"
                } else {
                    "Open chest"
                },
                if ready { 1 } else { 3 },
            ) {
                self.g.add(reward);
                self.g.chests[i] = true;
                self.back();
                self.gift(
                    u,
                    format!("Chest opened • New relic: {}", RELICS[i * 2 + 1].0),
                )
            }
        } else {
            if u.panel(740., 367., "Royal Council") {
                self.back();
                return;
            }
            u.head(REALM[i], 640., 282., 32., 650., SUN);
            u.mid(
                "This land is free. Choose one permanent blessing for your kingdom.",
                640.,
                329.,
                20.,
                685.,
                TEXT,
            );
            for j in 0..2 {
                let x = 312. + j as f32 * 337.;
                u.icon([0, 11][j], x + 151., 393., 58.);
                if u.btn(
                    x,
                    450.,
                    312.,
                    52.,
                    ["City production +12%", "Legion attack +4.5%"][j],
                    2,
                ) && self.g.choice[i] == 0
                {
                    self.g.choice[i] = j as u8 + 1;
                    self.back();
                    self.gift(u, "Your kingdom has a permanent blessing")
                }
            }
        }
    }
    pub fn building(&mut self, u: &Ui, i: usize) {
        let g = &self.g;
        let l = g.levels[i];
        if u.panel(802., 488., format!("{}   •   Lv. {l}", BUILD[i])) {
            self.back();
            return;
        }
        frame(267., 202., 265., 287., INK, EDGE);
        u.sprite(
            &u.buildings,
            i + if l >= 7 {
                20
            } else if l >= 3 {
                10
            } else {
                0
            },
            5,
            6,
            271.,
            if i == 0 { 201. } else { 147. },
            256.,
            256.,
            false,
            WHITE,
        );
        if i == 7 {
            u.dragon(g.pet, 398., 307., 1.8)
        }
        u.mid(format!("Level  {l} / {MAX}"), 400., 456., 19., 230., SUN);
        u.wrap(PURPOSE[i], 569., 220., 19., 416., TEXT, false);
        let info = match i {
            0 => format!("Hero cap: Lv. {}", g.hero_max()),
            1..=4 => format!(
                "Production: +{:.1} {} / min",
                g.rate(i - 1) * 60.,
                GOODS[i - 1]
            ),
            5 => format!("Capacity: {} troops per squad", g.capacity()),
            6 => format!("Research cap: Lv. {l}"),
            7 => format!("Dragon cap: Lv. {}", 2 * l),
            8 => format!("Weapon cap: Lv. {l}"),
            _ => format!("Expedition yield: {}x base materials", l + 2),
        };
        u.fit(info, 569., 326., 19., 421., MINT);
        sep(569., 355., 419.);
        let work = Work::Build(i);
        let (price, t) = g.offer(work);
        let blocked = g.reason(work);
        if let Some(j) = g.job(work) {
            u.mid(
                format!("Building  •  {}", clock(j.left)),
                779.,
                399.,
                20.,
                400.,
                TEXT,
            );
            bar(584., 437., 392., 17., 1. - j.left / j.total, MINT)
        } else if l < MAX {
            u.mid(
                format!("Lv. {}    •    {}", l + 1, clock(t)),
                779.,
                390.,
                20.,
                400.,
                SUN,
            );
            u.cost(g, price, 779., 440., 425., true)
        } else {
            u.mid("Building at maximum level", 779., 412., 21., 418., SUN)
        }
        if u.btn(267., 519., 265., 54., SPECIAL[i], 2) {
            self.enter_building(i);
            return;
        }
        if u.btn(
            561.,
            519.,
            447.,
            54.,
            blocked.unwrap_or("Upgrade"),
            if blocked.is_some() { 3 } else { 1 },
        ) {
            self.work(u, work);
            self.back()
        }
    }
}
