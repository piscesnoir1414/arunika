use crate::{data::*, game::*};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Site(usize),
    Eclipse(usize),
    Tower(u32),
}
impl Field {
    pub fn zone(self) -> usize {
        match self {
            Self::Site(n) | Self::Eclipse(n) => n / 7,
            Self::Tower(f) => ((f - 1) / 5 % 4) as usize,
        }
    }
    pub fn name(self) -> String {
        match self {
            Self::Site(n) => SITES[n].to_owned(),
            Self::Eclipse(n) => format!("Eclipse • {}", SITES[n]),
            Self::Tower(f) => format!("Tower • Floor {f}"),
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Site(n) | Self::Eclipse(n) => n,
            Self::Tower(f) => f as usize + 4,
        }
    }
    pub fn boss(self) -> bool {
        match self {
            Self::Site(n) | Self::Eclipse(n) => n % 7 == 6,
            Self::Tower(f) => f % 5 == 0,
        }
    }
    pub fn trait_name(self) -> &'static str {
        if self.boss() {
            return [
                "Boss • Area strike and mist shield",
                "Boss • Area strike and sand fury",
                "Boss • Area strike and freeze",
                "Boss • Area strike and energy drain",
            ][self.zone()];
        }
        match self.index() % 7 {
            1 => "Fortified • Shielded for the first 5s",
            2 => "Raiders • Start with +40% attack",
            4 => "Healers • Recover health every 8s",
            5 => "Venom • Faster attacks",
            _ => "Patrol • Standard tactics",
        }
    }
    pub fn loot(self, g: &Game) -> Cost {
        let first = match self {
            Self::Site(n) => g.stars[n] == 0,
            Self::Eclipse(n) => g.trials[n] == 0,
            _ => true,
        };
        let tier = self.zone() as u32 + 1;
        let n = if first {
            if self.boss() {
                4
            } else {
                2
            }
        } else {
            1
        };
        let k = n
            * tier
            * if matches!(self, Self::Eclipse(_)) {
                3
            } else {
                1
            };
        [110 * k, 140 * k, 120 * k, 180 * k, 3 * k, 6 * k, 3 * k].map(|v| {
            if g.relics[7] {
                v * 3 / 2
            } else {
                v
            }
        })
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Squad {
    pub id: usize,
    pub kind: usize,
    pub count: u32,
    pub hp: f32,
    pub max: f32,
    pub atk: f32,
    pub mana: f32,
    pub shield: f32,
    pub stun: f32,
    pub fury: f32,
    pub timer: f32,
    pub swing: f32,
    pub flash: f32,
}
impl Squad {
    pub fn alive(&self) -> bool {
        self.hp > 0.
    }
    pub fn ratio(&self) -> f32 {
        self.hp / self.max
    }
    pub fn power(&self) -> u32 {
        if self.alive() {
            (self.max * self.atk * 11.).sqrt() as u32
        } else {
            0
        }
    }
    pub fn ready(&self) -> bool {
        self.alive() && self.mana >= 1. && self.stun <= 0.
    }
}
pub fn ally(g: &Game, i: usize) -> Squad {
    let id = g.team[i];
    let kind = id % 3;
    let count = g.troops(i);
    let l = g.heroes[id] as f32;
    let strength = (0.66 + 0.34 * (count as f32 / 30.).sqrt())
        * (1. + (l - 1.) * 0.081)
        * (1. + (count as f32 - 30.) * 0.010)
        * (1. + g.gear[kind] as f32 * 0.107);
    let max = strength
        * [1220., 880., 1060.][kind]
        * (1. + 0.06 * g.research[4] as f32 + if g.clan == 1 { 0.15 } else { 0. });
    let atk = strength
        * [79., 109., 92.][kind]
        * (1.
            + 0.06 * g.research[3] as f32
            + if g.clan == 0 { 0.1 } else { 0. }
            + g.votes(2) as f32 * 0.045);
    let max = max * if g.relics[4] { 1.18 } else { 1. };
    let atk = atk * if g.relics[0] { 1.14 } else { 1. };
    Squad {
        id,
        kind,
        count,
        hp: if count > 0 { max } else { 0. },
        max,
        atk,
        timer: 0.6 + i as f32 * 0.29,
        mana: if g.relics[1] { 0.57 } else { 0.22 },
        ..Default::default()
    }
}
pub fn foe(f: Field, i: usize) -> Squad {
    let n = f.index();
    let kind = [
        [2, 0, 1],
        [0, 1, 2],
        [1, 2, 0],
        [0, 2, 1],
        [2, 1, 0],
        [1, 0, 2],
        [2, 0, 1],
    ][(n + f.zone() * 2 + if matches!(f, Field::Eclipse(_)) { 3 } else { 0 }) % 7][i];
    let boss = f.boss() && i == 1;
    let k = n as f32;
    let strength = if matches!(f, Field::Eclipse(_)) {
        7.4 + 0.55 * k + 0.0125 * k * k
    } else {
        0.74 + 0.079 * k + 0.008 * k * k
    };
    let max = strength * [1210., 890., 1040.][kind] * if boss { 2. } else { 1. };
    let atk = strength * [80., 109., 95.][kind] * if boss { 1.28 } else { 1. };
    Squad {
        id: if boss { 11 } else { 9 + (n + i) % 3 },
        kind,
        count: (strength * 27.) as u32,
        hp: max,
        max,
        atk,
        timer: 1.1 + i as f32 * 0.29,
        mana: 0.05,
        shield: if !f.boss() && n % 7 == 1 { 5. } else { 0. },
        fury: if !f.boss() && n % 7 == 2 { 6. } else { 0. },
        ..Default::default()
    }
}
pub fn power(g: &Game) -> u32 {
    (0..3).map(|i| ally(g, i).power()).sum()
}
pub fn advantage(a: usize, b: usize) -> f32 {
    if (a + 2) % 3 == b {
        1.30
    } else if a == b {
        1.
    } else {
        0.86
    }
}
#[derive(Clone, Copy)]
pub struct Effect {
    pub from: usize,
    pub to: usize,
    pub delta: i32,
    pub age: f32,
    pub magic: bool,
}
pub struct Battle {
    pub field: Field,
    pub squads: [Squad; 6],
    pub time: f32,
    pub focus: Option<usize>,
    pub charge: f32,
    pub pet: usize,
    pub power: f32,
    rate: f32,
    haste: f32,
    pub breath: f32,
    pub order: Option<usize>,
    pub fx: Vec<Effect>,
    pub banner: Option<(String, f32)>,
    pub end: Option<bool>,
    pub paused: bool,
    pub speed: usize,
    pub auto: bool,
    pub rumble: f32,
    pub sound: usize,
}
pub struct Report {
    pub won: bool,
    pub field: Field,
    pub stars: u8,
    pub reward: Cost,
    pub losses: [u32; 3],
    pub duration: f32,
    pub story: Option<usize>,
    pub recruit: Option<usize>,
}
impl Battle {
    pub fn new(g: &Game, field: Field) -> Self {
        let squads = std::array::from_fn(|i| {
            let mut s = if i < 3 { ally(g, i) } else { foe(field, i - 3) };
            s.hp *= 1.55;
            s.max *= 1.55;
            s
        });
        Self {
            field,
            squads,
            time: 0.,
            focus: None,
            charge: if g.relics[5] { 0.56 } else { 0.31 },
            pet: g.pet,
            power: (1. + (g.dragon[g.pet] - 1) as f32 * 0.115)
                * if g.relics[5] { 1.96 } else { 1. },
            rate: 1. + g.research[5] as f32 * 0.08,
            haste: if g.relics[6] { 1.15 } else { 1. },
            breath: 0.,
            order: None,
            fx: vec![],
            banner: None,
            end: None,
            paused: false,
            speed: 1,
            auto: g.auto,
            rumble: 0.,
            sound: 0,
        }
    }
    fn target(&self, i: usize) -> Option<usize> {
        if i < 3 {
            if let Some(j) = self.focus {
                if self.squads[j].alive() {
                    return Some(j);
                }
            }
        }
        let a = if i < 3 { 3 } else { 0 };
        (a..a + 3)
            .filter(|&j| self.squads[j].alive())
            .min_by_key(|j| (j % 3).abs_diff(i % 3))
    }
    pub fn command(&mut self, k: usize) {
        if self.order.is_some() || self.end.is_some() || self.time < 1.3 {
            return;
        }
        self.order = Some(k);
        for j in 0..3 {
            let s = &mut self.squads[j];
            match k {
                0 => s.fury = s.fury.max(0.) + 5.,
                1 => s.shield = s.shield.max(0.) + 6.,
                _ => {
                    s.stun = 0.;
                    self.heal(j, 0.18)
                }
            }
        }
        self.sound = 3;
        self.banner = Some((
            ["Order • Charge!", "Order • Guard!", "Order • Rally!"][k].into(),
            1.5,
        ));
    }
    fn hit(&mut self, i: usize, j: usize, k: f32, magic: bool) {
        if !self.squads[j].alive() {
            return;
        }
        let a = self.squads[i];
        let b = &mut self.squads[j];
        let mult = if magic { 1. } else { advantage(a.kind, b.kind) }
            * if a.fury > 0. { 1.4 } else { 1. }
            * if b.shield > 0. { 0.55 } else { 1. };
        let dmg = (a.atk * k * mult).max(1.);
        b.hp = (b.hp - dmg).max(0.);
        b.flash = 0.21;
        b.mana = (b.mana + 0.018).min(1.);
        self.fx.push(Effect {
            from: i,
            to: j,
            delta: -(dmg as i32),
            age: 0.,
            magic,
        });
        self.squads[i].swing = 0.37;
        self.sound = self.sound.max(if magic { 3 } else { 2 });
        if !self.squads[j].alive() && self.focus == Some(j) {
            self.focus = None
        }
    }
    fn heal(&mut self, i: usize, k: f32) {
        let s = &mut self.squads[i];
        if s.alive() {
            let v = (k * s.max).min(s.max - s.hp);
            s.hp += v;
            if v > 1. {
                self.fx.push(Effect {
                    from: i,
                    to: i,
                    delta: v as i32,
                    age: 0.,
                    magic: true,
                })
            }
        }
    }
    pub fn skill(&mut self, i: usize) {
        if self.end.is_some() || !self.squads[i].ready() {
            return;
        }
        let Some(j) = self.target(i) else { return };
        let id = self.squads[i].id;
        self.squads[i].mana = 0.;
        if i < 3 {
            self.banner = Some((format!("{} • {}", HERO[id], SKILL[id]), 1.15));
            self.sound = 3;
        }
        match id {
            0 => {
                self.hit(i, j, 2., true);
                for s in &mut self.squads[..3] {
                    s.shield = s.shield.max(5.)
                }
            }
            1 => {
                for t in 3..6 {
                    self.hit(i, t, 2.1, true)
                }
            }
            2 => {
                for t in 0..3 {
                    self.heal(t, 0.19)
                }
            }
            3 => {
                self.hit(i, j, 3., true);
                for s in &mut self.squads[..3] {
                    s.fury = s.fury.max(5.)
                }
            }
            4 => {
                self.hit(i, j, 4.5, true);
                self.squads[j].stun = 2.
            }
            5 => {
                let t = (0..3)
                    .filter(|&t| self.squads[t].alive())
                    .min_by_key(|&t| (self.squads[t].ratio() * 100.) as u32)
                    .unwrap_or(i);
                self.heal(t, 0.42);
                self.squads[t].shield = 6.
            }
            6 => {
                for t in 3..6 {
                    self.hit(i, t, 1.7, true)
                }
                self.heal(i, 0.22)
            }
            7 => self.hit(
                i,
                j,
                if self.squads[j].ratio() < 0.4 { 8. } else { 5. },
                true,
            ),
            8 => {
                for t in 3..6 {
                    self.hit(i, t, 1.8, true);
                    self.squads[t].stun = 2.5
                }
            }
            _ if self.field.boss() && i == 4 => {
                for t in 0..3 {
                    self.hit(i, t, 1.6, true)
                }
                let zone = self.field.zone();
                match zone {
                    0 => self.squads[4].shield = 3.,
                    1 => {
                        for s in &mut self.squads[3..] {
                            s.fury = 3.5
                        }
                    }
                    2 => self.squads[j].stun = 2.5,
                    _ => {
                        for s in &mut self.squads[..3] {
                            s.mana = (s.mana - 0.23).max(0.)
                        }
                    }
                }
                self.rumble = 0.31;
                self.banner = Some((
                    ["Mist Shield", "Sand Fury", "Ice Shackles", "Soul Eclipse"][zone].into(),
                    1.1,
                ));
            }
            _ => self.hit(i, j, 2.15, true),
        }
    }
    pub fn unleash(&mut self) {
        if self.charge < 1. || self.end.is_some() {
            return;
        }
        self.charge = 0.;
        self.breath = 1.1;
        self.rumble = 0.65;
        self.sound = 4;
        self.banner = Some((
            format!(
                "{} • {}",
                DRAGON[self.pet],
                ["Firestorm", "Ice Wave", "Forest Wind"][self.pet]
            ),
            1.6,
        ));
        let Some(i) = (0..3)
            .filter(|&i| self.squads[i].alive())
            .max_by_key(|&i| self.squads[i].atk as u32)
        else {
            return;
        };
        for j in 3..6 {
            if self.squads[j].alive() {
                self.hit(i, j, [3.1, 1.6, 1.4][self.pet] * self.power.sqrt(), true);
                if let Some(fx) = self.fx.last_mut() {
                    fx.from = 6
                }
            }
            if self.pet == 1 {
                self.squads[j].stun = 3.
            }
            if self.pet == 2 {
                self.heal(j - 3, 0.17 * self.power.sqrt())
            }
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.paused || self.end.is_some() {
            return;
        }
        self.time += dt;
        self.rumble = (self.rumble - dt).max(0.);
        self.breath = (self.breath - dt).max(0.);
        for fx in &mut self.fx {
            fx.age += dt
        }
        self.fx.retain(|f| f.age < 0.88);
        if let Some((_, ref mut t)) = self.banner {
            *t -= dt;
            if *t < 0. {
                self.banner = None
            }
        }
        if self.time < 1.3 {
            return;
        }
        self.charge = (self.charge + dt * (0.067 + self.power * 0.008)).min(1.);
        if self.auto {
            self.unleash()
        }
        if !self.field.boss() && self.field.index() % 7 == 4 && self.time % 8. < dt {
            for i in 3..6 {
                self.heal(i, 0.09)
            }
        }
        for i in 0..6 {
            let s = &mut self.squads[i];
            if !s.alive() {
                continue;
            }
            s.stun -= dt;
            s.shield -= dt;
            s.fury -= dt;
            s.swing -= dt;
            s.flash -= dt;
            if s.stun > 0. {
                continue;
            }
            s.mana = (s.mana + dt * if i < 3 { 0.091 * self.rate } else { 0.075 }).min(1.);
            s.timer -= dt;
            if s.timer <= 0. {
                s.timer = [1.72, 1.93, 1.85][s.kind]
                    * if i >= 3 && !self.field.boss() && self.field.index() % 7 == 5 {
                        0.81
                    } else if i < 3 {
                        1. / self.haste
                    } else {
                        1.
                    };
                if let Some(j) = self.target(i) {
                    self.hit(i, j, 1., false)
                }
            }
            if i >= 3 || self.auto {
                self.skill(i)
            }
        }
        if !self.squads[3..].iter().any(Squad::alive) {
            self.end = Some(true)
        } else if self.time >= 90. || !self.squads[..3].iter().any(Squad::alive) {
            self.end = Some(false)
        }
    }
    pub fn finish(&self, g: &mut Game) -> Report {
        let won = self.end == Some(true);
        let mut losses = [0; 3];
        let mut stars = 0;
        let mut reward = [0; 7];
        let mut story = None;
        let prev = g.wins();
        for s in &self.squads[..3] {
            let n =
                (s.count as f32 * (1. - s.ratio()) * if won { 0.16 } else { 0.23 }).round() as u32;
            let lost = n.min(g.units[s.kind].saturating_sub(3));
            g.units[s.kind] -= lost;
            losses[s.kind] += lost;
        }
        if won {
            reward = self.field.loot(g);
            g.add(reward);
            match self.field {
                Field::Site(n) | Field::Eclipse(n) => {
                    stars = 1
                        + u8::from(self.squads[..3].iter().all(Squad::alive))
                        + u8::from(self.time <= 28.);
                    if matches!(self.field, Field::Eclipse(_)) {
                        g.trials[n] = g.trials[n].max(stars)
                    } else {
                        if n % 7 == 6 && g.stars[n] == 0 {
                            story = Some(n / 7 + 1);
                            g.pending_story = story;
                        }
                        g.stars[n] = g.stars[n].max(stars)
                    }
                }
                Field::Tower(f) => g.floor = f,
            }
        }
        let recruit = UNLOCK.iter().position(|&n| prev < n && g.wins() >= n);
        g.auto = self.auto;
        Report {
            won,
            field: self.field,
            stars,
            reward,
            losses,
            duration: self.time,
            story,
            recruit,
        }
    }
}
