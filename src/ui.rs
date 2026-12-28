use crate::game::{Cost, Game};
use macroquad::{audio::*, prelude::*};
use std::cell::Cell;

pub const fn c(v: u32) -> Color {
    Color::new(
        ((v >> 16) & 255) as f32 / 255.,
        ((v >> 8) & 255) as f32 / 255.,
        (v & 255) as f32 / 255.,
        1.,
    )
}
pub const INK: Color = c(0x091424);
pub const PANEL: Color = c(0x14263d);
pub const BOX: Color = c(0x213a54);
pub const EDGE: Color = c(0x46627c);
pub const SUN: Color = c(0xffd276);
pub const RIM: Color = c(0xc88849);
pub const TEXT: Color = c(0xfff3d6);
pub const MUTED: Color = c(0xb5c9d8);
pub const MINT: Color = c(0x71ebca);
pub const BAD: Color = c(0xff9481);
pub const LILAC: Color = c(0xcfadff);
pub fn alpha(mut color: Color, a: f32) -> Color {
    color.a = a;
    color
}
pub fn rect(x: f32, y: f32, w: f32, h: f32, t: Color) {
    draw_rectangle(x.round(), y.round(), w.round(), h.round(), t)
}
pub fn diamond(x: f32, y: f32, r: f32, t: Color) {
    draw_poly(x, y, 4, r, 0., t)
}
pub fn bevel(x: f32, y: f32, w: f32, h: f32, b: f32, col: Color) {
    rect(x + b, y, w - b * 2., h, col);
    rect(x, y + b, b, h - 2. * b, col);
    rect(x + w - b, y + b, b, h - 2. * b, col);
    for dx in [b, w - b] {
        for dy in [b, h - b] {
            let u = x + dx;
            let v = y + dy;
            draw_triangle(
                vec2(u, v),
                vec2(u + if dx == b { -b } else { b }, v),
                vec2(u, v + if dy == b { -b } else { b }),
                col,
            )
        }
    }
}
pub fn frame(x: f32, y: f32, w: f32, h: f32, fill: Color, edge: Color) {
    bevel(x, y, w, h, 7., INK);
    bevel(x + 1., y + 1., w - 2., h - 2., 6., edge);
    bevel(x + 3., y + 3., w - 6., h - 6., 5., fill);
    rect(x + 8., y + 3., w - 16., 1., alpha(WHITE, 0.1));
    rect(x + 8., y + h - 5., w - 16., 2., alpha(INK, 0.31));
}
pub fn bar(x: f32, y: f32, w: f32, h: f32, k: f32, fill: Color) {
    rect(x, y, w, h, INK);
    let w = (w - 4.) * k.clamp(0., 1.);
    rect(x + 2., y + 2., w, h - 4., fill);
    rect(x + 2., y + 2., w, 1., alpha(WHITE, 0.4))
}
pub fn sep(x: f32, y: f32, w: f32) {
    rect(x, y, w, 1., RIM);
    diamond(x + w / 2., y, 5., PANEL);
    diamond(x + w / 2., y, 3., SUN)
}
pub fn short(n: u32) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f32 / 1e6)
    } else if n >= 100_000 {
        format!("{:.1}k", n as f32 / 1e3)
    } else if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}
pub fn clock(t: f32) -> String {
    let n = t.ceil() as u32;
    if n >= 3600 {
        format!("{}h {}m", n / 3600, n / 60 % 60)
    } else {
        format!("{:02}:{:02}", n / 60, n % 60)
    }
}
pub fn key(k: KeyCode) -> bool {
    is_key_pressed(k)
}
pub fn tex(bytes: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(bytes, None);
    t.set_filter(FilterMode::Nearest);
    t
}
macro_rules! image {
    ($n:literal) => {
        tex(include_bytes!(concat!("../assets/", $n, ".png")))
    };
}
pub struct Ui {
    pub title: Texture2D,
    pub valley: Texture2D,
    pub maps: [Texture2D; 4],
    pub battles: [Texture2D; 4],
    pub buildings: Texture2D,
    pub soldiers: Texture2D,
    pub crest: Texture2D,
    faces: Texture2D,
    icons: Texture2D,
    dragons: Texture2D,
    normal: Font,
    fancy: Font,
    pub mouse: Vec2,
    pub click: Cell<bool>,
    pub cursor: Cell<bool>,
    pub allow: Cell<bool>,
    pub sfx: Cell<usize>,
    pub t: f32,
    pub reduce: bool,
    sounds: Vec<Sound>,
    track: usize,
    vol: u8,
}
impl Ui {
    pub async fn new() -> Self {
        let mut sounds = vec![];
        macro_rules! audio {($($n:literal),*)=>{$(sounds.push(load_sound_from_bytes(include_bytes!(concat!("../assets/",$n,".ogg"))).await.unwrap());)*}}
        audio!("dawn", "click", "hit", "skill", "roar", "win", "lose", "gift", "war");
        Self {
            title: image!("sunset"),
            valley: image!("valley"),
            maps: [
                image!("map0"),
                image!("map1"),
                image!("map2"),
                image!("map3"),
            ],
            battles: [
                image!("battle0"),
                image!("battle1"),
                image!("battle2"),
                image!("battle3"),
            ],
            buildings: image!("build"),
            soldiers: image!("soldiers"),
            crest: image!("crest"),
            faces: image!("heroes"),
            icons: image!("icons"),
            dragons: image!("dragons"),
            normal: load_ttf_font_from_bytes(include_bytes!("../assets/body.ttf")).unwrap(),
            fancy: load_ttf_font_from_bytes(include_bytes!("../assets/display.ttf")).unwrap(),
            mouse: Vec2::ZERO,
            click: Cell::new(false),
            cursor: Cell::new(false),
            allow: Cell::new(true),
            sfx: Cell::new(0),
            t: 0.,
            reduce: false,
            sounds,
            track: 99,
            vol: 0,
        }
    }
    pub fn begin(&mut self, reduce: bool) {
        let (w, h) = (screen_width().max(1.), screen_height().max(1.));
        let sc = (w / 1280.).min(h / 720.);
        let (x, y) = ((w - 1280. * sc) / 2., (h - 720. * sc) / 2.);
        clear_background(INK);
        set_camera(&Camera2D {
            target: vec2(640., 360.),
            zoom: vec2(2. * sc / w, 2. * sc / h),
            ..Default::default()
        });
        let (mx, my) = mouse_position();
        self.mouse = vec2((mx - x) / sc, (my - y) / sc);
        self.click.set(is_mouse_button_pressed(MouseButton::Left));
        self.cursor.set(false);
        self.allow.set(true);
        self.sfx.set(0);
        self.reduce = reduce;
        self.t = if reduce { 0. } else { get_time() as f32 };
    }
    pub fn end(&mut self, fight: bool, music: u8, sfx: u8) {
        rect(-4096., -4096., 4096., 8192., INK);
        rect(1280., -4096., 4096., 8192., INK);
        rect(0., -4096., 1280., 4096., INK);
        rect(0., 720., 1280., 4096., INK);
        macroquad::miniquad::window::set_mouse_cursor(if self.cursor.get() {
            macroquad::miniquad::CursorIcon::Pointer
        } else {
            macroquad::miniquad::CursorIcon::Default
        });
        let track = if fight { 8 } else { 0 };
        let v = music as f32 * 0.065;
        if self.track != track {
            if self.track < self.sounds.len() {
                stop_sound(&self.sounds[self.track])
            }
            self.track = track;
            play_sound(
                &self.sounds[track],
                PlaySoundParams {
                    looped: true,
                    volume: v,
                },
            )
        }
        if music != self.vol {
            set_sound_volume(&self.sounds[track], v);
            self.vol = music;
        }
        let n = self.sfx.get();
        if n > 0 && sfx > 0 {
            play_sound(
                &self.sounds[n],
                PlaySoundParams {
                    looped: false,
                    volume: sfx as f32 * if n == 2 || n == 1 { 0.047 } else { 0.095 },
                },
            )
        }
        set_default_camera();
    }
    pub fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.allow.get() && Rect::new(x, y, w, h).contains(self.mouse)
    }
    pub fn hit(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if !self.over(x, y, w, h) {
            return false;
        }
        self.cursor.set(true);
        if self.click.replace(false) {
            self.sfx.set(1);
            true
        } else {
            false
        }
    }
    fn print(
        &self,
        s: &str,
        x: f32,
        y: f32,
        size: f32,
        max: f32,
        color: Color,
        center: bool,
        display: bool,
    ) {
        if s.is_empty() {
            return;
        }
        let f = Some(if display { &self.fancy } else { &self.normal });
        let px = if size >= 50. {
            100
        } else if display {
            44
        } else {
            26
        };
        let m = measure_text(s, f, px, 1.);
        let scale = (size / px as f32).min(max / m.width.max(0.1));
        let x = if center { x - m.width * scale / 2. } else { x };
        let y = y + size.min(px as f32 * scale) * 0.338;
        draw_text_ex(
            s,
            x.round(),
            y.round(),
            TextParams {
                font: f,
                font_size: px,
                font_scale: scale,
                color,
                ..Default::default()
            },
        );
    }
    pub fn txt(&self, s: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) {
        self.print(s.as_ref(), x, y, size, 1500., color, false, false)
    }
    pub fn fit(&self, s: impl AsRef<str>, x: f32, y: f32, size: f32, max: f32, color: Color) {
        self.print(s.as_ref(), x, y, size, max, color, false, false)
    }
    pub fn mid(&self, s: impl AsRef<str>, x: f32, y: f32, size: f32, max: f32, color: Color) {
        self.print(s.as_ref(), x, y, size, max, color, true, false)
    }
    pub fn head(&self, s: impl AsRef<str>, x: f32, y: f32, size: f32, max: f32, color: Color) {
        self.print(s.as_ref(), x, y, size, max, color, true, true)
    }
    pub fn wrap(&self, s: &str, x: f32, mut y: f32, size: f32, w: f32, color: Color, center: bool) {
        let mut row = String::new();
        for word in s.split_whitespace() {
            let next = format!("{row} {word}");
            if measure_text(&next, Some(&self.normal), 26, size / 26.).width > w && !row.is_empty()
            {
                self.print(&row, x, y, size, w, color, center, false);
                row.clear();
                y += size * 1.37
            }
            if !row.is_empty() {
                row.push(' ')
            }
            row.push_str(word)
        }
        self.print(&row, x, y, size, w, color, center, false)
    }
    pub fn sprite(
        &self,
        t: &Texture2D,
        i: usize,
        cols: usize,
        rows: usize,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        flip: bool,
        tint: Color,
    ) {
        let a = t.width() / cols as f32;
        let b = t.height() / rows as f32;
        draw_texture_ex(
            t,
            x.round(),
            y.round(),
            tint,
            DrawTextureParams {
                source: Some(Rect::new(
                    (i % cols) as f32 * a,
                    (i / cols) as f32 * b,
                    a,
                    b,
                )),
                dest_size: Some(vec2(w, h)),
                flip_x: flip,
                ..Default::default()
            },
        );
    }
    pub fn pic(&self, t: &Texture2D, x: f32, y: f32, w: f32, h: f32) {
        self.sprite(t, 0, 1, 1, x, y, w, h, false, WHITE)
    }
    pub fn bg(&self, t: &Texture2D) {
        self.pic(t, 0., 0., 1280., 720.)
    }
    pub fn icon(&self, i: usize, x: f32, y: f32, size: f32) {
        self.sprite(
            &self.icons,
            i,
            8,
            4,
            x - size / 2.,
            y - size / 2.,
            size,
            size,
            false,
            WHITE,
        )
    }
    pub fn face(&self, i: usize, x: f32, y: f32, size: f32, edge: Color) {
        frame(x - 4., y - 4., size + 8., size + 8., INK, edge);
        self.sprite(&self.faces, i, 3, 4, x, y, size, size, false, WHITE)
    }
    pub fn dragon(&self, i: usize, x: f32, y: f32, s: f32) {
        self.sprite(
            &self.dragons,
            i + 3 * ((self.t * 3.) as usize % 2),
            3,
            2,
            x - 44. * s,
            y - 32. * s + (self.t * 3.).sin() * 3.,
            88. * s,
            64. * s,
            false,
            WHITE,
        )
    }
    // 0 secondary, 1 primary, 2 jade, 3 disabled, 4 danger.
    pub fn btn(&self, x: f32, y: f32, w: f32, h: f32, s: impl AsRef<str>, style: usize) -> bool {
        let hover = style != 3 && self.over(x, y, w, h);
        let (bg, edge, fg) = match style {
            1 => (c(0xeaa245), c(0xffe39a), c(0x311e23)),
            2 => (c(0x15615e), c(0x42c6ab), TEXT),
            3 => (c(0x26354a), c(0x3b5167), c(0x96a9ba)),
            4 => (c(0x803b42), c(0xe27758), TEXT),
            _ => (BOX, EDGE, TEXT),
        };
        bevel(x, y + 3., w, h, 7., alpha(INK, 0.7));
        frame(x, y, w, h, bg, if hover { TEXT } else { edge });
        if style == 1 {
            rect(x + 5., y + 4., w - 10., h * 0.39, alpha(c(0xffdf78), 0.48));
            rect(x + 6., y + h - 6., w - 12., 2., c(0x98522b))
        }
        if hover {
            bevel(x + 3., y + 3., w - 6., h - 6., 5., alpha(WHITE, 0.12))
        }
        self.mid(
            s,
            x + w / 2.,
            y + h / 2. - 1.,
            if h >= 46. { 20. } else { 17. },
            w - 16.,
            fg,
        );
        style != 3 && self.hit(x, y, w, h)
    }
    pub fn panel(&self, w: f32, h: f32, title: impl AsRef<str>) -> bool {
        let x = 640. - w / 2.;
        let y = 360. - h / 2.;
        bevel(x - 6., y + 4., w + 12., h + 8., 12., alpha(INK, 0.72));
        frame(x, y, w, h, PANEL, RIM);
        rect(x + 5., y + 5., w - 10., 55., BOX);
        for u in [x + 4., x + w - 4.] {
            for v in [y + 4., y + h - 4.] {
                diamond(u, v, 6., RIM);
                diamond(u, v, 3., SUN)
            }
        }
        sep(x + 22., y + 60., w - 44.);
        self.head(title, 640., y + 31., 32., w - 125., SUN);
        self.btn(x + w - 50., y + 12., 36., 36., "X", 0)
    }
    pub fn cost(&self, g: &Game, cost: Cost, x: f32, y: f32, width: f32, price: bool) {
        let len = cost.iter().filter(|&&n| n > 0).count() as f32;
        let w = (width / len).min(108.);
        let mut x = x - (len - 1.) * w * 0.5;
        for (i, &n) in cost.iter().enumerate() {
            if n == 0 {
                continue;
            }
            self.icon(i, x - w * 0.30, y, 29.);
            self.mid(
                short(n),
                x + w * 0.135,
                y,
                18.,
                w - 32.,
                if price && g.goods[i] < n { BAD } else { TEXT },
            );
            x += w;
        }
    }
    pub fn stars(&self, n: u8, x: f32, y: f32, size: f32) {
        for i in 0..3 {
            let u = x + (i as f32 - 1.) * size;
            self.sprite(
                &self.icons,
                20,
                8,
                4,
                u - size / 2.,
                y - size / 2.,
                size,
                size,
                false,
                if i < n { WHITE } else { c(0x605465) },
            )
        }
    }
}
