use super::*;

pub fn birds(u: &Ui, x: f32, y: f32, size: f32) {
    for i in 0..6 {
        let t = u.t + i as f32;
        let x = x + ((t * 13. + i as f32 * 17.) % 315.) * size;
        let y = y + (t * 0.89).sin() * 12. + ((i * 17) % 27) as f32;
        let v = (t * 5.6).sin() * 5. * size;
        for d in [-1., 1.] {
            draw_line(x, y, x + d * 6. * size, y - v, 1.9, INK);
            draw_line(
                x + d * 6. * size,
                y - v,
                x + d * 11. * size,
                y - v + 1.,
                1.5,
                INK,
            )
        }
    }
}
pub fn sparks(u: &Ui, x: f32, y: f32, w: f32, h: f32, n: i32, color: Color) {
    for i in 0..n {
        let k = i as f32 * 49.43;
        let t = (u.t * 0.13 + k * 0.13) % 1.;
        let v = (k * 319.2 % w) + (k + t * 6.).cos() * 12.;
        let r = 1.4 + 1.9 * (u.t * 1.9 + k).sin().abs();
        diamond(
            x + v,
            y + h - t * h,
            r,
            alpha(color, color.a * (t * std::f32::consts::PI).sin() * 0.87),
        )
    }
}
impl App {
    pub fn title(&mut self, u: &Ui) {
        u.bg(&u.title);
        birds(u, 568., 156., 0.85);
        sparks(u, 8., 85., 1240., 670., 96, SUN);
        for i in 0..52 {
            let k = i as f32;
            let y = 466. + k * 1.75;
            let x = 670. + (k * 36.7) % 128. + (u.t + k).sin() * 6.;
            rect(
                x,
                y,
                4. + (k * 1.7) % 17.,
                2.,
                alpha(TEXT, 0.45 + 0.45 * (u.t * 2. + k).cos()),
            )
        }
        for i in 0..14 {
            rect(
                896. + (i * 5 % 24) as f32,
                439. + (u.t * 49. + i as f32 * 13.) % 72.,
                2.,
                8.,
                alpha(WHITE, 0.6),
            )
        }
        let x = 326.;
        for d in [-1., 1.] {
            for j in 0..3 {
                let y = 116. + j as f32 * 8.;
                let span = 107. - j as f32 * 16.;
                draw_line(x + d * 42., y, x + d * span, y - 10., 2., SUN);
                diamond(x + d * (span + 5.), y - 10., 3., RIM)
            }
        }
        u.pic(&u.crest, x - 48., 66., 96., 96.);
        for (dy, col) in [(7., INK), (4., c(0x874823)), (1., SUN), (-1., c(0xffe5a2))] {
            u.head("ARUNIKA", x, 205. + dy, 108., 580., col)
        }
        sep(165., 268., 322.);
        rect(186., 253., 280., 30., alpha(INK, 0.88));
        u.mid("T H R O N E   O F   D A W N", x, 267., 19., 260., SUN);
        let can = self.saves[self.slot].is_some();
        if u.btn(
            x - 154.,
            338.,
            308.,
            59.,
            if can { "Continue" } else { "New game" },
            1,
        ) {
            if can {
                self.start(self.slot, false)
            } else {
                self.slot = self.saves.iter().position(Option::is_none).unwrap_or(0);
                self.open(if self.saves[self.slot].is_none() {
                    Create
                } else {
                    Slots
                })
            }
        }
        if can {
            u.mid(
                format!(
                    "{}   •   Palace Lv. {}",
                    self.saves[self.slot].as_ref().unwrap().city,
                    self.saves[self.slot].as_ref().unwrap().levels[0]
                ),
                x,
                316.,
                17.,
                310.,
                TEXT,
            )
        }
        if u.btn(x - 154., 412., 308., 52., "Choose kingdom", 0) {
            self.open(Slots)
        }
        if u.btn(x - 154., 478., 149., 49., "Guide", 0) {
            self.open(Guide(0))
        }
        if u.btn(x + 5., 478., 149., 49., "Settings", 0) {
            self.open(Options)
        }
        let quit = u.over(x - 66., 548., 132., 45.);
        u.mid("Quit", x, 568., 20., 130., if quit { SUN } else { MUTED });
        if u.hit(x - 66., 548., 132., 45.) {
            self.exit = true
        }
        u.txt("ARUNIKA   /   1.0", 30., 689., 14., MUTED);
    }
    pub fn home(&mut self, u: &Ui, page: Page) {
        match page {
            Slots => {
                if u.panel(770., 490., "Your Kingdoms") {
                    self.back();
                    return;
                }
                for i in 0..3 {
                    let y = 202. + i as f32 * 120.;
                    frame(292., y, 696., 103., BOX, EDGE);
                    if let Some(g) = &self.saves[i] {
                        u.face(g.team[0], 311., y + 16., 70., SUN);
                        u.fit(&g.city, 405., y + 31., 24., 270., TEXT);
                        u.txt(
                            format!("Palace Lv. {}  •  {} / 28 sites", g.levels[0], g.wins()),
                            405.,
                            y + 68.,
                            17.,
                            MUTED,
                        );
                        if u.btn(696., y + 27., 153., 48., "Continue", 1) {
                            self.start(i, false);
                            return;
                        }
                        if u.btn(860., y + 27., 109., 48., "Delete", 4) {
                            self.open(Erase(i));
                            return;
                        }
                    } else {
                        u.icon(8, 346., y + 50., 62.);
                        u.txt(format!("Kingdom {}", i + 1), 405., y + 32., 23., TEXT);
                        u.txt("Empty slot", 405., y + 68., 17., MUTED);
                        if u.btn(748., y + 27., 219., 48., "New game", 2) {
                            self.slot = i;
                            self.name.clear();
                            self.open(Create);
                            return;
                        }
                    }
                }
            }
            Erase(i) => {
                if u.panel(590., 268., "Delete kingdom?") {
                    self.back();
                    return;
                }
                u.mid(
                    format!(
                        "All progress in {} will be lost.",
                        self.saves[i].as_ref().unwrap().city
                    ),
                    640.,
                    332.,
                    21.,
                    538.,
                    TEXT,
                );
                u.mid("You cannot undo this action.", 640., 368., 18., 490., BAD);
                if u.btn(401., 399., 227., 54., "Cancel", 0) {
                    self.back()
                }
                if u.btn(649., 399., 227., 54., "Yes, delete", 4) {
                    if !self.preview {
                        for ext in ["bak", "json"] {
                            let p = folder().join(format!("kingdom{i}.{ext}"));
                            if p.exists() && std::fs::remove_file(p).is_err() {
                                self.tell("Could not delete the save file");
                                return;
                            }
                        }
                    }
                    self.saves[i] = None;
                    self.slot = self.saves.iter().position(Option::is_some).unwrap_or(0);
                    self.cfg.slot = self.slot;
                    self.config();
                    self.back()
                }
            }
            Create => {
                if u.panel(944., 612., "Found a Kingdom") {
                    self.back();
                    return;
                }
                u.mid("Kingdom name", 640., 145., 18., 400., MUTED);
                while let Some(ch) = get_char_pressed() {
                    if self.name.len() < 16
                        && (ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-')
                    {
                        self.name.push(ch)
                    }
                }
                if key(KeyCode::Backspace) {
                    self.name.pop();
                }
                frame(443., 165., 394., 49., INK, EDGE);
                u.mid(
                    if self.name.is_empty() {
                        "Arunika"
                    } else {
                        &self.name
                    },
                    640.,
                    188.,
                    23.,
                    348.,
                    if self.name.is_empty() { MUTED } else { TEXT },
                );
                u.mid(
                    "Type to rename your kingdom   •   Choose your house and first dragon",
                    640.,
                    240.,
                    17.,
                    790.,
                    MUTED,
                );
                for i in 0..3 {
                    let x = 204. + i as f32 * 296.;
                    let selected = self.clan == i;
                    let hover = u.over(x, 267., 280., 286.);
                    frame(
                        x,
                        267.,
                        280.,
                        286.,
                        if selected || hover { BOX } else { INK },
                        if selected { SUN } else { EDGE },
                    );
                    u.dragon(i, x + 140., 345., 2.1);
                    u.head(
                        CLAN[i],
                        x + 140.,
                        426.,
                        34.,
                        250.,
                        if selected { SUN } else { TEXT },
                    );
                    u.mid(GIFT[i], x + 140., 464., 18., 260., MINT);
                    u.mid(
                        ["Agni  •  Attack", "Tirta  •  Control", "Maruta  •  Healing"][i],
                        x + 140.,
                        503.,
                        18.,
                        256.,
                        MUTED,
                    );
                    if selected {
                        diamond(x + 140., 548., 8., SUN)
                    }
                    if u.hit(x, 267., 280., 286.) {
                        self.clan = i
                    }
                }
                if u.btn(484., 579., 312., 56., "Raise the banner", 1) || key(KeyCode::Enter) {
                    self.start(self.slot, true)
                }
            }
            Options => {
                if u.panel(616., 528., "Settings") {
                    self.back();
                    return;
                }
                for i in 0..2 {
                    let y = 191. + i as f32 * 57.;
                    u.txt(["Music", "Sound effects"][i], 380., y + 20., 20., TEXT);
                    let v = if i == 0 {
                        &mut self.cfg.music
                    } else {
                        &mut self.cfg.sfx
                    };
                    let old = *v;
                    if u.btn(648., y, 45., 40., "-", 0) {
                        *v = v.saturating_sub(1)
                    }
                    if u.btn(844., y, 45., 40., "+", 0) {
                        *v = (*v + 1).min(5)
                    }
                    for j in 0..5 {
                        rect(
                            705. + j as f32 * 26.,
                            y + 11.,
                            21.,
                            18.,
                            if j < *v { SUN } else { EDGE },
                        )
                    }
                    if *v != old {
                        self.config()
                    }
                }
                u.txt("Fullscreen   •   F11", 380., 325., 20., TEXT);
                if u.btn(
                    676.,
                    304.,
                    213.,
                    42.,
                    if self.cfg.full { "On" } else { "Off" },
                    if self.cfg.full { 2 } else { 0 },
                ) {
                    self.fullscreen()
                }
                u.txt("Reduce motion", 380., 380., 20., TEXT);
                if u.btn(
                    676.,
                    359.,
                    213.,
                    42.,
                    if self.cfg.reduce { "On" } else { "Off" },
                    if self.cfg.reduce { 2 } else { 0 },
                ) {
                    self.cfg.reduce = !self.cfg.reduce;
                    self.config()
                }
                sep(367., 428., 546.);
                if u.btn(378., 449., 247., 48., "Guide", 0) {
                    self.open(Guide(0))
                }
                if u.btn(644., 449., 249., 48., "Back", 1) {
                    self.back()
                }
                if self.playing {
                    if u.btn(378., 518., 515., 52., "Save and return to title", 2) && self.save() {
                        self.playing = false;
                        self.root(Title);
                        self.notice = None
                    }
                } else {
                    u.mid(
                        "Arunika: Throne of Dawn   •   Offline edition",
                        640.,
                        543.,
                        18.,
                        520.,
                        MUTED,
                    )
                }
            }
            Guide(i) => {
                if u.panel(794., 480., "Kingdom Guide") {
                    self.back();
                    return;
                }
                u.icon([8, 11, 9, 24, 28, 14, 16][i], 640., 228., 65.);
                u.head(HELP[i].0, 640., 288., 33., 680., SUN);
                u.wrap(HELP[i].1, 640., 342., 21., 675., TEXT, true);
                if u.btn(284., 517., 181., 48., "Previous", if i > 0 { 0 } else { 3 }) {
                    self.page = Guide(i - 1)
                }
                u.mid(
                    format!("{}   /   {}", i + 1, HELP.len()),
                    640.,
                    541.,
                    19.,
                    150.,
                    MUTED,
                );
                if u.btn(
                    815.,
                    517.,
                    181.,
                    48.,
                    if i + 1 < HELP.len() { "Next" } else { "Done" },
                    1,
                ) {
                    if i + 1 < HELP.len() {
                        self.page = Guide(i + 1)
                    } else {
                        self.back()
                    }
                }
            }
            Story(i) => {
                u.bg(&u.title);
                rect(0., 0., 1280., 720., alpha(INK, 0.2));
                sparks(u, 40., 20., 1170., 660., 80, SUN);
                frame(170., 338., 940., 325., alpha(INK, 0.94), RIM);
                u.pic(&u.crest, 590., 274., 100., 100.);
                u.head(TALE[i].0, 640., 409., 43., 860., SUN);
                u.wrap(TALE[i].1, 640., 462., 21., 838., TEXT, true);
                if u.btn(
                    491.,
                    581.,
                    298.,
                    53.,
                    if i == 0 {
                        "Enter city"
                    } else if i == 4 {
                        "Celebrate victory"
                    } else {
                        "Continue"
                    },
                    1,
                ) || key(KeyCode::Enter)
                {
                    self.finish_story(i)
                }
            }
            Return => {
                let (sec, gain, n) = self.offline.unwrap();
                if u.panel(790., 366., "Welcome Back") {
                    self.back();
                    return;
                }
                u.mid(
                    format!("Time away: {}   •   Jobs completed: {}", clock(sec), n),
                    640.,
                    295.,
                    21.,
                    700.,
                    MUTED,
                );
                u.cost(&self.g, gain, 640., 355., 714., false);
                u.mid(
                    "All resources have been added to your stores.",
                    640.,
                    408.,
                    18.,
                    600.,
                    MINT,
                );
                let action = if self.g.pending_story.is_some() {
                    "Continue story"
                } else {
                    "Enter city"
                };
                if u.btn(497., 451., 286., 54., action, 1) {
                    self.back()
                }
            }
            _ => unreachable!(),
        }
    }
}
