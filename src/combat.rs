use super::*;
use crate::home::sparks;

fn position(b: &Battle, i: usize) -> Vec2 {
    if i == 6 {
        return vec2(204., 289.);
    }
    let s = b.squads[i];
    let side = if i < 3 { -1. } else { 1. };
    let walk = (b.time / 1.6).min(1.);
    let offset = if s.kind == 1 { 163. } else { 64. };
    vec2(
        640. + side * (330. - walk * (330. - offset) - s.swing.max(0.) * 102.),
        328. + (i % 3) as f32 * 96.,
    )
}
fn unit_row(u: &Ui, x: f32, y: f32, s: Squad, edge: Color) {
    frame(x, y, 375., 73., BOX, edge);
    u.face(s.id, x + 10., y + 10., 53., edge);
    u.icon(17 + s.kind, x + 101., y + 36., 42.);
    u.txt(
        if s.id < 9 { HERO[s.id] } else { CLASS[s.kind] },
        x + 139.,
        y + 22.,
        20.,
        TEXT,
    );
    u.fit(
        if s.id < 9 {
            format!("{} {}", s.count, CLASS[s.kind])
        } else {
            format!("{} troops", s.count)
        },
        x + 139.,
        y + 50.,
        16.,
        146.,
        MUTED,
    );
    u.mid(short(s.power()), x + 318., y + 36., 19., 88., SUN);
}
impl App {
    pub fn brief(&mut self, u: &Ui, f: Field) {
        if u.panel(1020., 614., f.name()) {
            self.back();
            return;
        }
        let z = f.zone();
        let name = if f.boss() { BOSS[z] } else { FOE[z] };
        let p = power(&self.g);
        let e: u32 = (0..3).map(|i| foe(f, i).power()).sum();
        u.mid(
            format!("{}   •   {}", self.g.city, short(p)),
            365.,
            149.,
            23.,
            370.,
            MINT,
        );
        u.mid(
            format!("{name}   •   {}", short(e)),
            915.,
            149.,
            23.,
            370.,
            BAD,
        );
        for i in 0..3 {
            let y = 180. + i as f32 * 83.;
            let a = ally(&self.g, i);
            let b = foe(f, i);
            let v = advantage(a.kind, b.kind);
            unit_row(u, 175., y, a, MINT);
            unit_row(u, 730., y, b, BAD);
            u.mid(
                if v > 1. {
                    "Advantage"
                } else if v < 1. {
                    "Weak"
                } else {
                    "Even"
                },
                640.,
                y + 35.,
                19.,
                135.,
                if v > 1. {
                    MINT
                } else if v < 1. {
                    BAD
                } else {
                    MUTED
                },
            );
        }
        u.mid(f.trait_name(), 640., 454., 19., 856., SUN);
        sep(202., 483., 876.);
        u.txt("Loot", 183., 524., 20., TEXT);
        u.cost(&self.g, f.loot(&self.g), 714., 524., 794., false);
        if u.btn(174., 577., 213., 55., "Formation", 0) {
            self.open(Formation(0))
        }
        if u.btn(400., 577., 202., 55., "Barracks", 0) {
            self.open(Train)
        }
        if u.btn(619., 577., 161., 55., "Relics", 0) {
            self.open(Relics(0))
        }
        if u.btn(
            796.,
            577.,
            306.,
            55.,
            if e > p * 3 / 2 {
                "Attack • High risk"
            } else {
                "Start battle"
            },
            1,
        ) {
            let mut b = Battle::new(&self.g, f);
            b.speed = self.battle_speed;
            self.battle = Some(b);
            self.notice = None;
            self.root(Fight);
            u.sfx.set(4)
        }
    }
    pub fn step_fight(&mut self, u: &Ui, dt: f32) {
        let Some(b) = &mut self.battle else { return };
        if key(KeyCode::Space) {
            b.paused = !b.paused
        }
        if key(KeyCode::A) {
            b.auto = !b.auto
        }
        for (i, k) in [KeyCode::Z, KeyCode::X, KeyCode::C].into_iter().enumerate() {
            if key(k) {
                b.command(i)
            }
        }
        if !b.paused {
            for (i, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
                .into_iter()
                .enumerate()
            {
                if key(k) {
                    b.skill(i)
                }
            }
            if key(KeyCode::Q) {
                b.unleash()
            }
        }
        let t = dt * [1., 2., 3.][b.speed];
        let steps = (t * 60.).ceil().max(1.) as u32;
        for _ in 0..steps {
            b.tick(t / steps as f32)
        }
        if b.sound != 0 {
            u.sfx.set(b.sound);
            b.sound = 0
        }
        if let Some(won) = b.end {
            self.battle_speed = b.speed;
            self.result = Some(b.finish(&mut self.g));
            self.root(Result);
            self.save();
            u.sfx.set(if won { 5 } else { 6 });
        }
    }
    pub fn fight(&mut self, u: &Ui) {
        let b = self.battle.as_mut().unwrap();
        let f = b.field;
        let z = f.zone();
        let can = self.page == Fight;
        let jolt = if u.reduce {
            0.
        } else {
            b.rumble * 6. * (b.time * 82.).sin()
        };
        u.pic(&u.battles[z], -4., -4. + jolt, 1288., 728.);
        if matches!(f, Field::Eclipse(_)) {
            rect(0., 0., 1280., 720., alpha(c(0x250f47), 0.43));
            draw_circle(810., 143., 58., c(0xfd844b));
            draw_circle(808., 141., 54., INK);
            sparks(u, 0., 100., 1278., 480., 82, LILAC);
        }
        if z >= 2 {
            sparks(
                u,
                0.,
                59.,
                1280.,
                502.,
                85,
                if z == 2 { WHITE } else { SUN },
            )
        }
        rect(0., 0., 1280., 73., alpha(INK, 0.93));
        rect(0., 71., 1280., 2., RIM);
        let mut retreat = false;
        if u.btn(14., 14., 99., 43., "Retreat", 4) {
            retreat = true
        }
        if u.btn(
            126.,
            14.,
            106.,
            43.,
            if b.paused { "Resume" } else { "Pause" },
            0,
        ) {
            b.paused = !b.paused
        }
        u.head(f.name(), 640., 29., 32., 510., TEXT);
        u.mid(
            format!("Time left   {}", clock((90. - b.time).max(0.))),
            640.,
            56.,
            16.,
            310.,
            SUN,
        );
        if u.btn(1016., 14., 94., 43., format!("{}x  >>", b.speed + 1), 0) {
            b.speed = (b.speed + 1) % 3
        }
        if u.btn(
            1122.,
            14.,
            142.,
            43.,
            if b.auto { "Auto" } else { "Manual" },
            if b.auto { 2 } else { 0 },
        ) {
            b.auto = !b.auto
        }
        for k in 0..2 {
            let x = if k == 0 { 26. } else { 910. };
            let c = if k == 0 { MINT } else { BAD };
            frame(x, 90., 344., 86., alpha(INK, 0.91), c);
            let ss = &b.squads[k * 3..k * 3 + 3];
            let hp = ss.iter().map(|s| s.hp).sum::<f32>();
            let max = ss.iter().map(|s| s.max).sum::<f32>();
            u.fit(
                if k == 0 {
                    self.g.city.as_str()
                } else if f.boss() {
                    BOSS[z]
                } else {
                    FOE[z]
                },
                x + 15.,
                114.,
                21.,
                212.,
                TEXT,
            );
            u.mid(
                format!("{:.0}%", 100. * hp / max),
                x + 287.,
                115.,
                20.,
                92.,
                c,
            );
            bar(x + 14., 138., 316., 18., hp / max, c)
        }
        if can && b.order.is_none() {
            for (i, name) in ["Z   Charge", "X   Guard", "C   Rally"].iter().enumerate() {
                let x = 395. + i as f32 * 166.;
                if u.btn(x, 170., 157., 42., name, if b.time < 1.3 { 3 } else { 0 }) {
                    b.command(i)
                }
                if u.over(x, 170., 157., 42.) {
                    frame(276., 514., 728., 47., INK, SUN);
                    u.mid(
                        [
                            "All squads deal 40% more damage for 5 seconds.",
                            "All squads take 45% less damage for 6 seconds.",
                            "Clear stuns and restore 18% health to all surviving squads.",
                        ][i],
                        640.,
                        537.,
                        18.,
                        682.,
                        TEXT,
                    );
                }
            }
        }
        if let Some((msg, _)) = &b.banner {
            frame(425., 107., 430., 49., INK, SUN);
            u.head(msg, 640., 131., 23., 401., SUN)
        } else if b.time < 1.5 {
            u.head("Fight!", 640., 129., 53., 490., INK)
        } else if b.order.is_none() {
            frame(478., 115., 324., 40., INK, RIM);
            u.mid("Choose one order per battle", 640., 134., 18., 294., SUN);
        }
        let element = [c(0xff732e), c(0x75e3ff), MINT][b.pet];
        if b.breath > 0. && !u.reduce {
            let t = b.breath / 1.1;
            for j in 0..3 {
                let p = position(b, j + 3);
                let end = p + vec2(34., -26.);
                let start = vec2(211., 245.);
                let q = start.lerp(end, ((1. - t) * 5.).min(1.));
                draw_line(
                    start.x,
                    start.y,
                    q.x,
                    q.y,
                    t * 27.,
                    alpha(element, t * 0.47),
                );
                draw_line(start.x, start.y, q.x, q.y, t * 8., alpha(TEXT, t * 0.91));
                for k in 0..29 {
                    let phase = k as f32 * 2.4;
                    let r = ((1. - t) * 170. + phase * 2.1) % 100.;
                    let v = end + Vec2::from_angle(phase) * r;
                    diamond(v.x, v.y, 3. + t * 6., alpha(element, t))
                }
            }
        }
        u.dragon(
            b.pet,
            204.,
            227.,
            1.45 + if u.reduce { 0. } else { b.breath * 0.67 },
        );
        if f.boss() {
            u.dragon((b.pet + 1) % 3, 1081., 231., 1.6)
        }
        for row in 0..3 {
            for i in [row, row + 3] {
                let pos = position(b, i);
                let s = b.squads[i];
                let enemy = i >= 3;
                let dir = if enemy { 1. } else { -1. };
                let color = if enemy { BAD } else { MINT };
                let bx = if enemy { 1046. } else { 49. };
                let by = pos.y - 47.;
                let hover = can
                    && enemy
                    && s.alive()
                    && (u.over(bx, by, 187., 68.) || u.over(pos.x - 60., pos.y - 61., 235., 80.));
                let focused = b.focus == Some(i);
                frame(
                    bx,
                    by,
                    187.,
                    68.,
                    if hover { BOX } else { alpha(INK, 0.91) },
                    if focused {
                        SUN
                    } else if s.alive() {
                        color
                    } else {
                        EDGE
                    },
                );
                u.icon(17 + s.kind, bx + 23., by + 21., 31.);
                u.fit(
                    if enemy { CLASS[s.kind] } else { HERO[s.id] },
                    bx + 43.,
                    by + 20.,
                    17.,
                    106.,
                    if s.alive() { TEXT } else { MUTED },
                );
                bar(bx + 11., by + 37., 165., 11., s.ratio(), color);
                bar(bx + 11., by + 51., 165., 7., s.mana, SUN);
                if !s.alive() {
                    u.mid("Fallen", bx + 151., by + 19., 15., 56., BAD);
                    continue;
                }
                if enemy {
                    if u.hit(bx, by, 187., 68.) || u.hit(pos.x - 60., pos.y - 61., 235., 80.) {
                        b.focus = if focused { None } else { Some(i) }
                    }
                    if focused || hover {
                        u.mid("FOCUS", bx + 150., by + 19., 14., 63., SUN);
                        draw_ellipse_lines(pos.x + 71., pos.y + 9., 116., 22., 0., 3., SUN)
                    }
                }
                let num = (s.ratio() * 8.).ceil() as i32;
                for k in (0..num).rev() {
                    let x = pos.x + dir * ((k % 4) as f32 * 36. + (k / 4) as f32 * 17.);
                    let y = pos.y - (k / 4) as f32 * 18.;
                    draw_ellipse(x, y, 24., 7., 0., alpha(INK, 0.42));
                }
                for k in (0..num).rev() {
                    let x = pos.x + dir * ((k % 4) as f32 * 36. + (k / 4) as f32 * 17.);
                    let y = pos.y - (k / 4) as f32 * 18.;
                    let pose = s.swing > 0. || b.time < 1.65;
                    let hop = if pose && !u.reduce {
                        (b.time * 21. + k as f32).sin() * 3.
                    } else {
                        0.
                    };
                    let scale = if f.boss() && i == 4 && k == 0 {
                        2.35
                    } else if k == 0 {
                        1.85
                    } else {
                        1.42
                    };
                    let tint = if s.stun > 0. {
                        c(0x7db8ff)
                    } else if s.flash > 0.09 {
                        c(0xff9985)
                    } else {
                        WHITE
                    };
                    u.sprite(
                        &u.soldiers,
                        s.kind + if enemy { 3 } else { 0 } + if pose { 6 } else { 0 },
                        3,
                        4,
                        x - 18. * scale,
                        y - 32. * scale + hop,
                        36. * scale,
                        34. * scale,
                        enemy,
                        tint,
                    );
                }
                if s.stun > 0. {
                    u.icon(23, pos.x, pos.y - 72., 35.)
                } else if s.shield > 0. {
                    u.icon(17, pos.x, pos.y - 72., 32.)
                } else if s.fury > 0. {
                    u.icon(26, pos.x, pos.y - 72., 35.)
                }
            }
        }
        // Combine simultaneous hits on one regiment so area spells stay readable.
        let mut totals = [[0_i32; 2]; 6];
        let mut ages = [[1_f32; 2]; 6];
        let mut magic = [false; 6];
        for fx in &b.fx {
            let mut end = position(b, fx.to);
            end.y -= 37.;
            let start = position(b, fx.from) - vec2(0., 35.);
            let t = fx.age;
            let c = if fx.delta > 0 {
                MINT
            } else if fx.magic {
                SUN
            } else {
                TEXT
            };
            if t < 0.23 && !u.reduce {
                let mut p = start.lerp(end, t / 0.23);
                let d = (end - start).normalize_or_zero() * if fx.magic { 67. } else { 24. };
                if !fx.magic && b.squads[fx.from].kind == 1 {
                    p.y -= (t * std::f32::consts::PI / 0.23).sin() * 42.;
                    for dy in [-9., 0., 9.] {
                        draw_line(p.x - d.x * 1.5, p.y + dy - d.y, p.x, p.y + dy, 3., INK);
                        diamond(p.x, p.y + dy, 4., SUN)
                    }
                } else {
                    draw_line(
                        p.x - d.x,
                        p.y - d.y,
                        p.x,
                        p.y,
                        if fx.magic { 8. } else { 3. },
                        if fx.from == 6 { element } else { c },
                    );
                    diamond(p.x, p.y, if fx.magic { 9. } else { 4. }, WHITE)
                }
            } else {
                let k = usize::from(fx.delta > 0);
                totals[fx.to][k] += fx.delta;
                ages[fx.to][k] = ages[fx.to][k].min(t);
                magic[fx.to] |= fx.magic;
                if t < 0.49 && !u.reduce {
                    for j in 0..8 {
                        let v = end + Vec2::from_angle(j as f32 * 0.785) * (t - 0.22) * 159.;
                        diamond(v.x, v.y, 4., c)
                    }
                }
            }
        }
        for i in 0..6 {
            for k in 0..2 {
                let total = totals[i][k];
                if total == 0 {
                    continue;
                }
                let offset = if i < 3 { -1. } else { 1. };
                let p = position(b, i)
                    + vec2(
                        offset * (65. + k as f32 * 81.),
                        -70. - if u.reduce { 0. } else { ages[i][k] * 31. },
                    );
                let value = format!("{total:+}");
                let width = (value.len() as f32 * 13. + 12.).min(94.);
                bevel(
                    p.x - width * 0.5,
                    p.y - 12.,
                    width,
                    24.,
                    4.,
                    alpha(INK, 0.83),
                );
                u.mid(
                    value,
                    p.x,
                    p.y - 1.,
                    20.,
                    width - 5.,
                    if k == 1 {
                        MINT
                    } else if magic[i] {
                        SUN
                    } else {
                        TEXT
                    },
                );
            }
        }
        rect(0., 581., 1280., 139., alpha(INK, 0.96));
        rect(0., 581., 1280., 2., RIM);
        for i in 0..4 {
            let x = 20. + i as f32 * 313.;
            let s = b.squads[i];
            let pet = i == 3;
            let ready = if pet { b.charge >= 1. } else { s.ready() };
            let live = pet || s.alive();
            let hovered = u.over(x, 598., 300., 106.);
            frame(
                x,
                598.,
                300.,
                106.,
                if ready { c(0x60412c) } else { PANEL },
                if ready {
                    SUN
                } else if hovered {
                    TEXT
                } else {
                    EDGE
                },
            );
            if !pet {
                u.face(s.id, x + 13., 615., 68., if live { RIM } else { EDGE })
            } else {
                u.dragon(b.pet, x + 49., 649., 0.97)
            }
            let label = if pet { DRAGON[b.pet] } else { HERO[s.id] };
            let skill = if pet {
                ["Firestorm", "Ice Wave", "Forest Wind"][b.pet]
            } else {
                SKILL[s.id]
            };
            u.fit(
                format!("[{}]   {label}", ["1", "2", "3", "Q"][i]),
                x + 98.,
                624.,
                20.,
                186.,
                if ready { SUN } else { TEXT },
            );
            u.fit(
                if live { skill } else { "Fallen" },
                x + 98.,
                653.,
                17.,
                180.,
                if live { MUTED } else { BAD },
            );
            bar(
                x + 97.,
                674.,
                186.,
                12.,
                if pet {
                    b.charge
                } else if live {
                    s.mana
                } else {
                    0.
                },
                if ready { SUN } else { c(0x4db9ed) },
            );
            if u.hit(x, 598., 300., 106.) && ready && !b.paused {
                if pet {
                    b.unleash()
                } else {
                    b.skill(i)
                }
            }
            if hovered {
                let info = if pet { BREATH[b.pet] } else { EFFECT[s.id] };
                frame(230., 520., 820., 46., INK, SUN);
                u.mid(info, 640., 542., 18., 791., TEXT)
            }
        }
        if b.paused && can {
            frame(460., 215., 360., 63., INK, SUN);
            u.mid("Paused  •  Space to resume", 640., 246., 21., 330., SUN)
        }
        if retreat {
            b.paused = true;
            self.open(Retreat)
        }
    }
    pub fn after_battle(&mut self) {
        let r = self.result.take().unwrap();
        self.battle = None;
        self.zone = r.field.zone();
        if let Some(i) = r.story {
            self.root(Story(i))
        } else {
            self.root(Map)
        }
    }
    pub fn outcome(&mut self, u: &Ui, page: Page) {
        if page == Retreat {
            if u.panel(588., 265., "Order a retreat?") {
                self.back();
                return;
            }
            u.wrap(
                "Your troops will return without loot. Losses are based on damage already taken.",
                640.,
                335.,
                20.,
                520.,
                TEXT,
                true,
            );
            if u.btn(384., 405., 245., 51., "Keep fighting", 2) {
                self.back()
            } else if u.btn(650., 405., 245., 51., "Retreat", 4) {
                let b = self.battle.as_mut().unwrap();
                b.end = Some(false);
                self.result = Some(b.finish(&mut self.g));
                self.root(Result);
                self.save();
            }
            return;
        }
        let r = self.result.as_ref().unwrap();
        if u.panel(
            830.,
            529.,
            if r.won {
                "Victory!"
            } else {
                "Legion in Retreat"
            },
        ) {
            self.after_battle();
            return;
        }
        if r.won {
            sparks(u, 218., 130., 796., 461., 48, SUN)
        }
        u.head(r.field.name(), 640., 200., 36., 710., TEXT);
        if !matches!(r.field, Field::Tower(_)) {
            u.stars(r.stars, 640., 256., 60.)
        } else {
            u.icon(21, 640., 257., 61.)
        }
        u.mid(
            format!(
                "Time {}   •   Lost: {} infantry, {} archers, {} cavalry",
                clock(r.duration),
                r.losses[0],
                r.losses[1],
                r.losses[2]
            ),
            640.,
            313.,
            18.,
            734.,
            MUTED,
        );
        sep(249., 347., 782.);
        if r.won {
            u.cost(&self.g, r.reward, 640., 395., 754., false);
            if let Some(i) = r.recruit {
                u.face(i, 418., 440., 52., SUN);
                u.mid(
                    format!("{} joins your legion!", HERO[i]),
                    679.,
                    467.,
                    21.,
                    380.,
                    MINT,
                )
            } else if r.field == Field::Eclipse(27) {
                u.mid(
                    "The final eclipse has passed. You earned the title Guardian of Dawn!",
                    640.,
                    463.,
                    22.,
                    717.,
                    SUN,
                )
            } else if let Some(n) = r.story {
                u.mid(
                    format!(
                        "New relic: {}   •   Equip it in the city",
                        RELICS[(n - 1) * 2].0
                    ),
                    640.,
                    463.,
                    20.,
                    690.,
                    MINT,
                )
            } else {
                u.mid(
                    "Loot added to the royal stores.",
                    640.,
                    463.,
                    19.,
                    690.,
                    MINT,
                )
            }
        } else {
            u.wrap("Replenish your troops at the Barracks and check the matchups in Formation. Replay earlier battles for tomes to level up your heroes.",640.,395.,20.,680.,TEXT,true)
        }
        let next = match r.field {
            Field::Site(n) => {
                if r.won {
                    Field::Site(self.g.next())
                } else {
                    Field::Site(n)
                }
            }
            Field::Eclipse(n) => Field::Eclipse(if r.won { self.g.next() } else { n }),
            Field::Tower(_) => Field::Tower(self.g.floor + 1),
        };
        if r.story.is_some() {
            if u.btn(493., 531., 294., 56., "Continue story", 1) {
                self.after_battle()
            }
        } else if u.btn(285., 531., 215., 55., "Map", 0) {
            self.after_battle()
        } else if u.btn(516., 531., 222., 55., "City", 0) {
            self.after_battle();
            self.root(City)
        } else if u.btn(
            754.,
            531.,
            239.,
            55.,
            if r.won { "Next battle" } else { "Try again" },
            1,
        ) {
            self.after_battle();
            self.zone = next.zone();
            self.open(Brief(next))
        }
    }
}
