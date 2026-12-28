#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]
mod battle;
mod combat;
mod data;
mod game;
mod home;
mod kingdom;
mod management;
#[cfg(test)]
mod tests;
mod ui;
use battle::*;
use data::*;
use game::*;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use ui::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Page {
    Title,
    Slots,
    Erase(usize),
    Create,
    Options,
    Guide(usize),
    Story(usize),
    Return,
    City,
    Map,
    Building(usize),
    Report,
    Market,
    Train,
    Study,
    Forge,
    Trips,
    Heroes(usize),
    Formation(usize),
    Dragons(usize),
    Goals(usize),
    Brief(Field),
    Fight,
    Result,
    Retreat,
    Council(usize),
    Treasure(usize),
    Relics(usize),
    Letters,
}
use Page::*;
#[derive(Serialize, Deserialize)]
struct Settings {
    music: u8,
    sfx: u8,
    full: bool,
    reduce: bool,
    slot: usize,
}
impl Settings {
    fn load() -> Self {
        std::fs::read(folder().join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Self {
                music: 3,
                sfx: 3,
                full: false,
                reduce: false,
                slot: 0,
            })
    }
}
struct App {
    g: Game,
    slot: usize,
    saves: [Option<Game>; 3],
    cfg: Settings,
    playing: bool,
    exit: bool,
    preview: bool,
    name: String,
    clan: usize,
    zone: usize,
    speed: usize,
    train_n: u32,
    trade_n: u32,
    page: Page,
    stack: Vec<Page>,
    notice: Option<(String, f32)>,
    save_in: f32,
    dirty: bool,
    offline: Option<(f32, Cost, usize)>,
    battle: Option<Battle>,
    result: Option<battle::Report>,
    battle_speed: usize,
}
impl App {
    fn new(preview: bool) -> Self {
        let mut cfg = Settings::load();
        cfg.slot = cfg.slot.min(2);
        cfg.music = cfg.music.min(5);
        cfg.sfx = cfg.sfx.min(5);
        if preview {
            cfg.music = 0;
            cfg.sfx = 0;
            cfg.full = false;
        }
        let saves = if preview {
            std::array::from_fn(|_| None)
        } else {
            std::array::from_fn(Game::load)
        };
        if saves[cfg.slot].is_none() {
            cfg.slot = saves.iter().position(Option::is_some).unwrap_or(0)
        }
        Self {
            g: Game::new("Arunika".into(), 0),
            slot: cfg.slot,
            saves,
            cfg,
            playing: false,
            exit: false,
            preview,
            name: String::new(),
            clan: 0,
            zone: 0,
            speed: 1,
            train_n: 20,
            trade_n: 100,
            page: Title,
            stack: vec![],
            notice: None,
            save_in: 4.,
            dirty: false,
            offline: None,
            battle: None,
            result: None,
            battle_speed: 0,
        }
    }
    fn open(&mut self, p: Page) {
        if let Some(idx) = self
            .stack
            .iter()
            .position(|page| std::mem::discriminant(page) == std::mem::discriminant(&p))
        {
            self.stack.truncate(idx);
            self.page = p;
            return;
        }
        self.stack.push(self.page);
        self.page = p;
    }
    fn root(&mut self, p: Page) {
        self.stack.clear();
        self.page = p;
    }
    fn back(&mut self) {
        if self.page == Create {
            self.slot = self.cfg.slot;
        }
        match self.page {
            Title => self.exit = true,
            City | Map => self.open(Options),
            Fight => {
                if let Some(b) = &mut self.battle {
                    b.paused = true
                }
                self.open(Retreat)
            }
            Retreat => {
                self.page = self.stack.pop().unwrap_or(Fight);
                if let Some(b) = &mut self.battle {
                    b.paused = false
                }
            }
            Result => self.after_battle(),
            Story(i) => self.finish_story(i),
            Return => {
                self.offline = None;
                self.resume_kingdom()
            }
            _ => {
                self.page = self
                    .stack
                    .pop()
                    .unwrap_or(if self.playing { City } else { Title })
            }
        }
    }
    fn tell(&mut self, s: impl Into<String>) {
        self.notice = Some((s.into(), 2.7));
    }
    fn gift(&mut self, u: &Ui, s: impl Into<String>) {
        self.tell(s);
        u.sfx.set(7);
        self.dirty = true;
    }
    fn config(&mut self) {
        if !self.preview
            && write_file("settings.json", &serde_json::to_vec(&self.cfg).unwrap()).is_err()
        {
            self.tell("Could not save settings")
        }
    }
    fn save(&mut self) -> bool {
        if !self.playing || self.preview {
            return true;
        }
        self.save_in = 5.;
        self.dirty = false;
        if self.g.save(self.slot).is_err() {
            self.tell("Save failed. Check free space and folder permissions.");
            false
        } else {
            self.saves[self.slot] = Some(self.g.clone());
            true
        }
    }
    fn start(&mut self, slot: usize, fresh: bool) {
        self.playing = true;
        self.slot = slot;
        self.cfg.slot = slot;
        self.config();
        self.speed = 1;
        self.offline = None;
        if fresh {
            self.g = Game::new(
                if self.name.trim().is_empty() {
                    "Arunika".into()
                } else {
                    self.name.trim().to_string()
                },
                self.clan,
            );
            self.zone = 0;
        } else if let Some(mut g) = self.saves[slot].clone() {
            let away = now().saturating_sub(g.saved).min(8 * 3600) as f32;
            let was = g.goods;
            let n = g.tick(away).len();
            self.zone = g.next() / 7;
            if away >= 30. {
                self.offline = Some((away, std::array::from_fn(|i| g.goods[i] - was[i]), n));
            }
            self.g = g;
        }
        self.resume_kingdom();
        self.save();
    }
    fn resume_kingdom(&mut self) {
        self.root(if self.offline.is_some() {
            Return
        } else {
            self.g.pending_story.map_or(City, Story)
        });
    }
    fn finish_story(&mut self, i: usize) {
        self.g.pending_story = None;
        self.save();
        if i == 0 {
            self.root(City)
        } else {
            self.zone = i.min(3);
            self.root(Map);
            if self.g.choice[i - 1] == 0 {
                self.open(Council(i - 1))
            }
        }
    }
    fn work(&mut self, u: &Ui, w: Work) {
        if self.g.start(w) {
            self.gift(u, format!("{} • Started", w.name()))
        }
    }
    fn enter_building(&mut self, i: usize) {
        let p = match i {
            4 => Market,
            5 => Train,
            6 => Study,
            7 => Dragons(self.g.pet),
            8 => Forge,
            9 => Trips,
            _ => Report,
        };
        self.open(p)
    }
    fn nav(&mut self, n: usize) {
        match n {
            0 => self.root(City),
            1 => self.root(Map),
            2 => self.open(Heroes(self.g.team[0])),
            3 => self.open(Formation(0)),
            4 => self.open(Dragons(self.g.pet)),
            5 => self.open(Goals(self.g.objective().unwrap_or(0) / 6)),
            _ => self.open(Train),
        }
    }
    fn update(&mut self, u: &Ui, dt: f32) {
        if let Some((_, t)) = &mut self.notice {
            *t -= dt;
            if *t <= 0. {
                self.notice = None
            }
        }
        if self.playing {
            let done = self.g.tick(dt * [1., 2., 5.][self.speed]);
            if let Some(w) = done.first() {
                self.dirty = true;
                if !matches!(self.page, Fight | Result) {
                    self.gift(u, format!("{} complete!", w.name()))
                }
            }
            self.save_in -= dt;
            if self.save_in <= 0. || self.dirty {
                self.save();
            }
        }
        if self.page == Fight {
            self.step_fight(u, dt.min(0.18))
        }
        if key(KeyCode::F11) {
            self.fullscreen()
        }
        if key(KeyCode::Escape) || is_mouse_button_pressed(MouseButton::Right) {
            self.back();
            u.click.set(false);
            return;
        }
        if matches!(self.page, City | Map) {
            for (i, k) in [
                KeyCode::K,
                KeyCode::P,
                KeyCode::H,
                KeyCode::L,
                KeyCode::N,
                KeyCode::M,
                KeyCode::B,
            ]
            .into_iter()
            .enumerate()
            {
                if key(k) {
                    self.nav(i);
                    break;
                }
            }
        }
    }
    fn fullscreen(&mut self) {
        self.cfg.full = !self.cfg.full;
        set_fullscreen(self.cfg.full);
        self.config()
    }
    fn draw(&mut self, u: &Ui) {
        let page = self.page;
        let modal = !matches!(page, Title | City | Map | Fight);
        u.allow.set(!modal);
        if !self.playing {
            self.title(u)
        } else if matches!(page, Fight | Retreat | Result) {
            self.fight(u)
        } else {
            if page == Map
                || self.stack.contains(&Map)
                || matches!(page, Brief(_) | Treasure(_) | Council(_))
            {
                self.world(u)
            } else {
                self.city(u)
            }
            self.hud(u);
        }
        if modal {
            rect(0., 0., 1280., 720., alpha(INK, 0.68))
        }
        u.allow.set(true);
        match page {
            Title | City | Map | Fight => {}
            Slots | Erase(_) | Create | Options | Guide(_) | Story(_) | Return => {
                self.home(u, page)
            }
            Building(i) => self.building(u, i),
            Report | Market | Train | Study | Forge | Trips => self.manage(u, page),
            Heroes(i) => self.heroes(u, i),
            Formation(i) => self.formation(u, i),
            Dragons(i) => self.dragons(u, i),
            Goals(i) => self.goals(u, i),
            Relics(i) => self.relics(u, i),
            Letters => self.letters(u),
            Brief(f) => self.brief(u, f),
            Retreat | Result => self.outcome(u, page),
            Council(i) | Treasure(i) => self.reward(u, i, page),
        }
        if let Some((s, _)) = &self.notice {
            let w = (s.chars().count() as f32 * 9.7 + 65.).clamp(210., 690.);
            let y = if modal { 669. } else { 81. };
            frame(640. - w / 2., y, w, 39., INK, SUN);
            u.mid(s, 640., y + 18., 18., w - 24., TEXT)
        }
        if self.playing && u.sfx.get() > 0 && !matches!(page, Fight | Retreat) {
            self.dirty = true
        }
    }
}
fn conf() -> Conf {
    let img = Image::from_file_with_format(include_bytes!("../assets/crest.png"), None).unwrap();
    let icon = macroquad::miniquad::conf::Icon {
        big: img.bytes.clone().try_into().unwrap(),
        medium: std::array::from_fn(|i| img.bytes[i / 128 * 512 + (i % 128) / 4 * 8 + i % 4]),
        small: std::array::from_fn(|i| img.bytes[i / 64 * 1024 + (i % 64) / 4 * 16 + i % 4]),
    };
    Conf {
        window_title: "Arunika • Throne of Dawn".into(),
        window_width: 1280,
        window_height: 720,
        icon: Some(icon),
        high_dpi: true,
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}
#[macroquad::main(conf)]
async fn main() {
    prevent_quit();
    let preview = std::env::args().any(|v| v == "--gallery");
    let mut a = App::new(preview);
    let mut u = Ui::new().await;
    if a.cfg.full {
        set_fullscreen(true)
    }
    if preview {
        gallery(&mut a, &mut u).await;
        return;
    }
    loop {
        let dt = get_frame_time().min(3600.);
        u.begin(a.cfg.reduce);
        a.update(&u, dt);
        a.draw(&u);
        u.end(a.page == Fight || a.page == Retreat, a.cfg.music, a.cfg.sfx);
        if is_quit_requested() || a.exit {
            a.save();
            break;
        }
        clear_input_queue();
        next_frame().await;
    }
}
async fn gallery(a: &mut App, u: &mut Ui) {
    std::fs::create_dir_all("captures").unwrap();
    for (j, page) in [
        Title,
        Slots,
        Create,
        Guide(1),
        Story(0),
        City,
        Map,
        Building(0),
        Market,
        Report,
        Train,
        Study,
        Forge,
        Trips,
        Heroes(1),
        Formation(1),
        Dragons(0),
        Goals(0),
        Brief(Field::Site(0)),
        Fight,
        Result,
        Options,
        Council(1),
        Treasure(0),
        Letters,
        Relics(3),
        Fight,
        City,
        Map,
        Map,
        Map,
        Fight,
        Brief(Field::Eclipse(27)),
        Story(4),
    ]
    .into_iter()
    .enumerate()
    {
        a.playing = j >= 4;
        a.page = page;
        a.stack.clear();
        if page == Fight {
            let mut b = Battle::new(&a.g, Field::Site(0));
            for _ in 0..345 {
                b.tick(1. / 60.)
            }
            a.battle = Some(b)
        }
        if page == Result {
            let b = a.battle.as_mut().unwrap();
            for _ in 0..5600 {
                b.tick(1. / 60.)
            }
            a.result = Some(b.finish(&mut a.g))
        }
        if j == 26 {
            let mut b = Battle::new(&a.g, Field::Site(6));
            for _ in 0..640 {
                b.tick(1. / 60.)
            }
            a.battle = Some(b)
        }
        if j == 27 {
            a.g.played = 525.;
            a.g.levels = [8; 10];
        }
        if j >= 28 {
            a.zone = (j - 27).min(3);
            a.g.stars = [3; 28];
            a.g.choice = [1; 4];
            a.g.dusk = j >= 30;
            a.g.trials[..26].fill(3);
            a.g.research = [8; 6];
            a.g.gear = [10; 3];
            a.g.heroes = [31; 9];
            a.g.units = [520; 3];
            a.g.team = [3, 7, 8];
        }
        if j == 31 {
            let mut b = Battle::new(&a.g, Field::Eclipse(27));
            for _ in 0..414 {
                b.tick(1. / 60.)
            }
            a.battle = Some(b)
        }
        u.begin(false);
        u.mouse = vec2(-10., -10.);
        u.click.set(false);
        a.draw(u);
        u.end(false, 0, 0);
        get_screen_data().export_png(&format!("captures/{j:02}.png"));
        next_frame().await;
    }
}
