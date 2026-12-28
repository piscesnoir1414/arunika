use crate::data::*;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

pub type Cost = [u32; 7];
pub const MAX: u32 = 10;
pub const LIMIT: u32 = 999_999_999;
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn folder() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Arunika-English")
}
pub fn write_file(name: &str, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder())?;
    let dst = folder().join(name);
    let tmp = dst.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    if dst.exists() && Game::read(&dst).is_some() {
        fs::copy(&dst, dst.with_extension("bak"))?;
    }
    fs::rename(tmp, dst)
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub enum Work {
    Build(usize),
    Train(usize, u32),
    Study(usize),
    Travel(usize),
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Job {
    pub work: Work,
    pub left: f32,
    pub total: f32,
}
impl Work {
    pub fn name(self) -> String {
        match self {
            Work::Build(i) => BUILD[i].to_string(),
            Work::Train(i, n) => format!("{n} {}", CLASS[i]),
            Work::Study(i) => SCIENCE[i].to_string(),
            Work::Travel(i) => TRIPS[i].to_string(),
        }
    }
    pub fn group(self) -> usize {
        match self {
            Work::Build(_) => 0,
            Work::Train(..) => 1,
            Work::Study(_) => 2,
            Work::Travel(_) => 3,
        }
    }
}
pub const TRIPS: [&str; 3] = ["Crystal Cave", "Ancient Ruins", "Steel Mine"];
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    pub city: String,
    pub clan: usize,
    pub saved: u64,
    pub played: f64,
    pub goods: Cost,
    fraction: [f64; 4],
    pub levels: [u32; 10],
    pub research: [u32; 6],
    pub gear: [u32; 3],
    pub jobs: Vec<Job>,
    pub units: [u32; 3],
    pub heroes: [u32; 9],
    pub team: [usize; 3],
    pub dragon: [u32; 3],
    pub pet: usize,
    pub stars: [u8; 28],
    pub floor: u32,
    pub trained: u32,
    pub journeys: u32,
    pub claimed: [bool; 18],
    pub chests: [bool; 4],
    pub choice: [u8; 4],
    pub auto: bool,
    #[serde(default)]
    pub relics: [bool; 8],
    #[serde(default)]
    pub letters: usize,
    #[serde(default)]
    pub due: f64,
    #[serde(default)]
    pub dusk: bool,
    #[serde(default)]
    pub trials: [u8; 28],
    #[serde(default)]
    pub pending_story: Option<usize>,
}
impl Game {
    pub fn new(city: String, clan: usize) -> Self {
        Self {
            city,
            clan,
            saved: now(),
            played: 0.,
            goods: [1600, 1550, 1250, 1200, 16, 16, 12],
            fraction: [0.; 4],
            levels: [1; 10],
            research: [0; 6],
            gear: [0; 3],
            jobs: vec![],
            units: [45; 3],
            heroes: [1; 9],
            team: [0, 1, 2],
            dragon: [1; 3],
            pet: clan,
            stars: [0; 28],
            floor: 0,
            trained: 0,
            journeys: 0,
            claimed: [false; 18],
            chests: [false; 4],
            choice: [0; 4],
            auto: true,
            relics: [false; 8],
            letters: 0,
            due: 0.,
            dusk: false,
            trials: [0; 28],
            pending_story: Some(0),
        }
    }
    pub fn owns(&self, i: usize) -> bool {
        let z = i / 2;
        if i % 2 == 0 {
            self.stars[z * 7 + 6] > 0
        } else {
            self.chests[z]
        }
    }
    pub fn equipped(&self) -> usize {
        self.relics.iter().filter(|&&v| v).count()
    }
    pub fn equip(&mut self, i: usize) -> bool {
        if !self.owns(i) || (!self.relics[i] && self.equipped() >= 2) {
            return false;
        }
        self.relics[i] = !self.relics[i];
        true
    }
    pub fn letter(&self) -> usize {
        self.letters % DISPATCH.len()
    }
    pub fn deal(&self, i: usize) -> (Cost, Cost) {
        let (cost, gift) = match self.letter() * 2 + i {
            0 => (None, (4, 8)),
            1 => (None, (0, 350)),
            2 => (Some((1, 160)), (6, 13)),
            3 => (None, (3, 180)),
            4 => (None, (5, 11)),
            5 => (None, (4, 9)),
            6 => (Some((0, 220)), (6, 16)),
            7 => (None, (1, 250)),
            8 => (Some((3, 200)), (5, 18)),
            9 => (None, (3, 230)),
            10 => (None, (2, 360)),
            11 => (Some((0, 150)), (4, 14)),
            12 => (None, (1, 320)),
            13 => (None, (5, 10)),
            14 => (None, (6, 9)),
            _ => (Some((2, 180)), (4, 18)),
        };
        let k = 1 + self.wins() / 7;
        let mut p = [0; 7];
        if let Some((g, n)) = cost {
            p[g] = n * k
        }
        let mut r = [0; 7];
        r[gift.0] = gift.1 * k;
        (p, r)
    }
    pub fn decide(&mut self, i: usize) -> bool {
        let (price, reward) = self.deal(i);
        if self.played < self.due || !self.pay(price) {
            return false;
        }
        self.add(reward);
        self.letters = self.letters.wrapping_add(1);
        self.due = self.played + 180.;
        true
    }
    fn valid(&self) -> bool {
        self.clan < 3
            && self.pet < 3
            && self.pending_story.is_none_or(|i| i < TALE.len())
            && self.team.iter().all(|&i| i < 9)
            && self.city.chars().count() <= 16
            && self.stars.iter().chain(&self.trials).all(|&x| x <= 3)
            && self.floor < 10000
            && self.units.iter().all(|&n| n >= 3)
            && self.equipped() <= 2
            && self.team[0] != self.team[1]
            && self.team[1] != self.team[2]
            && self.team[0] != self.team[2]
            && self.levels.iter().all(|&x| (1..=MAX).contains(&x))
            && self
                .research
                .iter()
                .chain(self.gear.iter())
                .all(|&x| x <= MAX)
            && self
                .heroes
                .iter()
                .chain(self.dragon.iter())
                .all(|&x| (1..=40).contains(&x))
            && self.goods.iter().all(|&x| x <= LIMIT)
            && self.units.iter().all(|&x| x <= LIMIT)
            && self.jobs.iter().all(|j| match j.work {
                Work::Build(i) => i < 10,
                Work::Train(i, n) => i < 3 && n <= 100,
                Work::Study(i) => i < 6,
                Work::Travel(i) => i < 3,
            })
    }
    fn read(path: &std::path::Path) -> Option<Self> {
        serde_json::from_slice::<Self>(&fs::read(path).ok()?)
            .ok()
            .filter(Self::valid)
    }
    pub fn load(slot: usize) -> Option<Self> {
        let path = folder().join(format!("kingdom{slot}.json"));
        Self::read(&path).or_else(|| Self::read(&path.with_extension("bak")))
    }
    pub fn save(&mut self, slot: usize) -> io::Result<()> {
        self.saved = now();
        write_file(&format!("kingdom{slot}.json"), &serde_json::to_vec(self)?)
    }
    pub fn rate(&self, i: usize) -> f64 {
        let base = [1.9, 1.45, 1.2, 1.05][i];
        let level = self.levels[i + 1] as f64;
        base * (0.25 + level * 0.75)
            * (1.
                + self.research[0] as f64 * 0.15
                + if self.clan == 2 { 0.25 } else { 0. }
                + self.wins() as f64 * 0.025
                + self.votes(1) * 0.12)
            * if self.relics[2] { 1.4 } else { 1. }
    }
    pub fn votes(&self, k: u8) -> f64 {
        self.choice.iter().filter(|&&v| v == k).count() as f64
    }
    pub fn add(&mut self, cost: Cost) {
        for (a, n) in self.goods.iter_mut().zip(cost) {
            *a = a.saturating_add(n).min(LIMIT)
        }
    }
    pub fn can(&self, cost: Cost) -> bool {
        self.goods.iter().zip(cost).all(|(&n, c)| n >= c)
    }
    pub fn pay(&mut self, cost: Cost) -> bool {
        if !self.can(cost) {
            return false;
        }
        for (a, n) in self.goods.iter_mut().zip(cost) {
            *a -= n
        }
        true
    }
    pub fn offer(&self, work: Work) -> (Cost, f32) {
        match work {
            Work::Build(i) => {
                let l = self.levels[i];
                let price = (l * l * 12 + l * 32 + 30) * if i == 0 { 3 } else { 1 };
                (
                    [0, price * 2, price * 3 / 2, price, 0, 0, 0],
                    (3. + l as f32 * l as f32 * 1.35) * if i == 0 { 1.65 } else { 1. }
                        / (1. + self.research[1] as f32 * 0.25)
                        * if self.relics[3] { 0.7 } else { 1. },
                )
            }
            Work::Train(i, n) => (
                [n * [3, 2, 4][i], n * [1, 2, 1][i], 0, n, 0, 0, 0],
                n as f32 * 0.32 / (1. + self.levels[5] as f32 * 0.14),
            ),
            Work::Study(i) => {
                let l = self.research[i] + 1;
                ([45 * l, 35 * l, 70 * l, 110 * l, 0, 0, 0], 8. * l as f32)
            }
            Work::Travel(i) => (
                [100 + 50 * i as u32, 0, 0, 55, 0, 0, 0],
                [75., 90., 110.][i],
            ),
        }
    }
    pub fn trip(&self, i: usize) -> Cost {
        let l = self.levels[9];
        let mut a = [0, 100 * l, 85 * l, 0, 0, 0, 0];
        a[4 + i] = (2 + l) * [4, 6, 4][i];
        a
    }
    pub fn job(&self, work: Work) -> Option<&Job> {
        self.jobs.iter().find(|j| j.work == work)
    }
    pub fn busy(&self, group: usize) -> Option<&Job> {
        self.jobs.iter().find(|j| j.work.group() == group)
    }
    pub fn reason(&self, work: Work) -> Option<&'static str> {
        match work {
            Work::Build(i) => {
                if self.levels[i] >= MAX {
                    return Some("Max level");
                }
                if i != 0 && self.levels[i] >= self.levels[0] {
                    return Some("Upgrade the Palace first");
                }
                if self.job(work).is_some() {
                    return Some("Under construction");
                }
                if self.jobs.iter().filter(|j| j.work.group() == 0).count()
                    > usize::from(self.levels[0] >= 3)
                {
                    return Some("All builders busy");
                }
            }
            Work::Study(i) if self.research[i] >= self.levels[6] => {
                return Some(if self.levels[6] >= MAX {
                    "Mastered"
                } else {
                    "Upgrade Academy"
                })
            }
            _ => {
                if self.busy(work.group()).is_some() {
                    return Some("In progress");
                }
            }
        }
        if !self.can(self.offer(work).0) {
            return Some("Need resources");
        }
        None
    }
    pub fn start(&mut self, work: Work) -> bool {
        if self.reason(work).is_some() {
            return false;
        }
        let (price, total) = self.offer(work);
        if !self.pay(price) {
            return false;
        }
        self.jobs.push(Job {
            work,
            total,
            left: total,
        });
        true
    }
    // Advance to each completion in order so an offline upgrade only affects subsequent production.
    pub fn tick(&mut self, mut seconds: f32) -> Vec<Work> {
        let mut done = vec![];
        self.played += seconds as f64;
        while seconds > 0. {
            let dt = self.jobs.iter().fold(seconds, |t, j| t.min(j.left.max(0.)));
            for i in 0..4 {
                let gain = self.fraction[i] + dt as f64 * self.rate(i);
                self.fraction[i] = gain.fract();
                self.goods[i] = (self.goods[i] + gain as u32).min(LIMIT)
            }
            seconds -= dt;
            for j in &mut self.jobs {
                j.left -= dt
            }
            while let Some(n) = self.jobs.iter().position(|j| j.left <= 0.) {
                let work = self.jobs.remove(n).work;
                done.push(work);
                match work {
                    Work::Build(i) => self.levels[i] += 1,
                    Work::Train(i, n) => {
                        self.units[i] = (self.units[i] + n).min(LIMIT);
                        self.trained = self.trained.saturating_add(n)
                    }
                    Work::Study(i) => self.research[i] += 1,
                    Work::Travel(i) => {
                        self.add(self.trip(i));
                        self.journeys = self.journeys.saturating_add(1)
                    }
                }
            }
        }
        done
    }
    pub fn hero_max(&self) -> u32 {
        self.levels[0] * 3 + 2
    }
    pub fn hero_cost(&self, i: usize) -> Cost {
        let l = self.heroes[i];
        [0, 0, 0, 25 * l, 0, 2 + l / 2, 0]
    }
    pub fn pet_cost(&self, i: usize) -> Cost {
        let l = self.dragon[i];
        [40 * l, 0, 0, 55 * l, 4 + l * 2, 0, 0]
    }
    pub fn gear_cost(&self, i: usize) -> Cost {
        let l = self.gear[i] + 1;
        [0, 0, 85 * l, 105 * l, 0, 0, 5 + 4 * l]
    }
    pub fn capacity(&self) -> u32 {
        22 + self.levels[5] * 8 + self.research[2] * 5
    }
    pub fn troops(&self, lane: usize) -> u32 {
        let t = self.team[lane] % 3;
        let n = self.team.iter().filter(|&&h| h % 3 == t).count() as u32;
        (self.units[t] / n).min(self.capacity())
    }
    pub fn wins(&self) -> u32 {
        self.stars.iter().filter(|&&n| n > 0).count() as u32
    }
    pub fn stars(&self, zone: usize) -> u32 {
        self.record()[zone * 7..zone * 7 + 7]
            .iter()
            .map(|&n| n as u32)
            .sum()
    }
    pub fn record(&self) -> &[u8; 28] {
        if self.dusk {
            &self.trials
        } else {
            &self.stars
        }
    }
    pub fn open(&self, n: usize) -> bool {
        let w = |i| self.record()[i] > 0;
        match n % 7 {
            0 => n == 0 || w(n - 1),
            1 => w(n - 1),
            2 => w(n - 2),
            3 => w(n - 1) || w(n - 2),
            4 => w(n - 1),
            5 => w(n - 2),
            _ => w(n - 1) && w(n - 2),
        }
    }
    pub fn next(&self) -> usize {
        (0..28)
            .find(|&n| self.record()[n] == 0 && self.open(n))
            .unwrap_or(27)
    }
    pub fn mission(&self, i: usize) -> (&'static str, u32, u32, Cost) {
        let (desc, count, total) = match i {
            0 => ("Upgrade the Palace to Lv. 2", self.levels[0], 2),
            1 => ("Capture one site", self.wins(), 1),
            2 => ("Train 20 new troops", self.trained, 20),
            3 => (
                "Raise a hero to Lv. 3",
                *self.heroes.iter().max().unwrap(),
                3,
            ),
            4 => (
                "Research a skill at the Academy",
                self.research.iter().sum(),
                1,
            ),
            5 => ("Craft a weapon at the Forge", self.gear.iter().sum(), 1),
            6 => (
                "Raise a dragon to Lv. 2",
                *self.dragon.iter().max().unwrap(),
                2,
            ),
            7 => ("Capture Mist Keep", (self.stars[6] > 0) as u32, 1),
            8 => ("Finish 2 Guild expeditions", self.journeys, 2),
            9 => ("Upgrade the Barracks to Lv. 4", self.levels[5], 4),
            10 => ("Clear Tower floor 5", self.floor, 5),
            11 => (
                "Collect 30 stars",
                self.stars.iter().map(|&x| x as u32).sum(),
                30,
            ),
            12 => ("Upgrade the Palace to Lv. 6", self.levels[0], 6),
            13 => ("Capture 20 sites", self.wins(), 20),
            14 => ("Train 500 troops", self.trained, 500),
            15 => ("Defeat Kala Niskala", (self.stars[27] > 0) as u32, 1),
            16 => (
                "Earn all 84 stars",
                self.stars.iter().map(|&x| x as u32).sum(),
                84,
            ),
            _ => ("Clear Tower floor 30", self.floor, 30),
        };
        let l = 1 + i as u32 / 3;
        (
            desc,
            count,
            total,
            [100 * l, 180 * l, 130 * l, 140 * l, 4 * l, 6 * l, 4 * l],
        )
    }
    pub fn ready(&self, i: usize) -> bool {
        let (_, n, t, _) = self.mission(i);
        !self.claimed[i] && n >= t
    }
    pub fn objective(&self) -> Option<usize> {
        (0..18)
            .find(|&i| self.ready(i))
            .or_else(|| (0..18).find(|&i| !self.claimed[i]))
    }
}
