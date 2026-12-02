//! Whack-a-Bug, one of the games (see arcade): bugs pop out of nine holes; click them before they
//! hide. Golden bugs are worth three. The rubber duck helps you debug: whack it and it costs two.
//! Three hearts: a bug that gets away costs one. It goes on, faster and faster, until the last one.

use crate::arcade::{Sfx, GROUND, TITLE, W};
use crate::prelude::*;

/// Seconds it takes to get to full speed (it goes on as long as there are hearts).
pub(crate) const RAMP: f32 = 60.0;
/// Hearts at the start.
pub(crate) const LIVES: u8 = 3;
const READY: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Bug,
    Gold,
    Duck,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Mole {
    pub kind: Kind,
    pub age: f32,
    pub life: f32,
    pub hit: Option<f32>, // seconds since it was whacked
}

pub(crate) struct Game {
    pub t: f32,
    pub holes: [Option<Mole>; 9],
    pub score: i32,
    pub hits: u32,
    pub lives: u8,
    pub over: bool,
    pub cheer: f32, // seconds since the last good whack, for the pet in the corner
    next: f32,
    seed: u32,
}

/// The hole `i` (its top edge is where a bug comes out), in layout units.
pub(crate) fn hole_rect(i: usize) -> RECT {
    let (c, r) = (i as i32 % 3, i as i32 / 3);
    let (w, h, gx) = (74, 58, 18);
    let x0 = 20;
    rc(x0 + c * (w + gx), TITLE + 18 + r * (h + 12), w, h)
}

impl Game {
    pub fn new(seed: u32) -> Game {
        Game { t: -READY, holes: [None; 9], score: 0, hits: 0, lives: LIVES, over: false, cheer: 9.0, next: 0.2, seed: seed | 1 }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn xp(&self) -> u32 {
        (self.score.max(0) as u32 / 3).min(10)
    }

    pub fn click(&mut self, x: f32, y: f32) -> Vec<Sfx> {
        let mut ev = Vec::new();
        if self.over || self.t < 0.0 {
            return ev;
        }
        for i in 0..9 {
            let r = hole_rect(i);
            let tall = rc(r.left, r.top - 20, r.right - r.left, r.bottom - r.top + 20); // a bug sticks out of its hole
            if !contains(&tall, x as i32, y as i32) {
                continue;
            }
            if let Some(m) = self.holes[i].as_mut().filter(|m| m.hit.is_none()) {
                m.hit = Some(0.0);
                match m.kind {
                    Kind::Bug => {
                        self.score += 1;
                        self.hits += 1;
                        self.cheer = 0.0;
                        ev.push(Sfx::Good);
                    }
                    Kind::Gold => {
                        self.score += 3;
                        self.hits += 1;
                        self.cheer = 0.0;
                        ev.push(Sfx::Great);
                    }
                    Kind::Duck => {
                        self.score -= 2;
                        ev.push(Sfx::Bad);
                    }
                }
            }
            break;
        }
        ev
    }

    pub fn step(&mut self, dt: f32) -> Vec<Sfx> {
        let mut ev = Vec::new();
        if self.over {
            return ev;
        }
        self.t += dt;
        self.cheer += dt;
        if self.t < 0.0 {
            return ev;
        }
        let mut got_away = 0;
        for h in self.holes.iter_mut() {
            if let Some(m) = h {
                m.age += dt;
                if let Some(t) = m.hit.as_mut() {
                    *t += dt;
                }
                let gone = m.hit.is_none() && m.age > m.life;
                if gone && m.kind == Kind::Bug {
                    got_away += 1; // a golden one or the duck slipping away costs nothing
                }
                if m.hit.is_some_and(|t| t > 0.3) || gone {
                    *h = None;
                }
            }
        }
        for _ in 0..got_away {
            self.lives = self.lives.saturating_sub(1);
            ev.push(Sfx::Bad);
            if self.lives == 0 {
                self.over = true;
                ev.push(Sfx::Over);
                return ev;
            }
        }
        self.next -= dt;
        if self.next <= 0.0 {
            let p = (self.t / RAMP).clamp(0.0, 1.0);
            self.next = 0.75 - 0.35 * p + 0.15 * self.rnd();
            let free: Vec<usize> = (0..9).filter(|&i| self.holes[i].is_none()).collect();
            if !free.is_empty() {
                let i = free[(self.rnd() * free.len() as f32) as usize % free.len()];
                let r = self.rnd();
                let kind = if r < 0.12 { Kind::Gold } else if r < 0.26 { Kind::Duck } else { Kind::Bug };
                let life = (1.1 - 0.45 * p) * if kind == Kind::Gold { 0.7 } else { 1.0 };
                self.holes[i] = Some(Mole { kind, age: 0.0, life, hit: None });
            }
        }
        ev
    }
}

pub(crate) const BUG: [&[u8]; 8] = [b"K.....K", b".K...K.", b"..KKK..", b".KRRRK.", b"KRKRKRK", b"KRRRRRK", b".KRRRK.", b"K.K.K.K"];
const DUCK: [&[u8]; 7] = [b"..KKK...", b".KYYYK..", b".KYKYK..", b"KyyYYYK.", b".KKYYYYK", b"..KYYYYK", b"...KKKK."];

pub(crate) unsafe fn draw(dc: HDC, z: f32, g: &Game, pet: &Pet) {
    let k = |v: i32| (v as f32 * z).round() as i32;
    let p = k(4).max(1);
    for i in 0..9 {
        let r = hole_rect(i);
        let (x, y, w, h) = (k(r.left), k(r.top), k(r.right - r.left), k(r.bottom - r.top));
        // the critter first, rising out of the hole, then the hole's front over its lower half
        if let Some(m) = g.holes[i] {
            let rise = (m.age / 0.15).min(1.0) * if m.hit.is_none() && m.age > m.life - 0.15 { ((m.life - m.age) / 0.15).max(0.0) } else { 1.0 };
            let art: &[&[u8]] = match m.kind {
                Kind::Duck => &DUCK,
                _ => &BUG,
            };
            let gold = m.kind == Kind::Gold;
            let (aw, ah) = (art[0].len() as i32 * p, art.len() as i32 * p);
            let top = y + h / 3 - (ah as f32 * rise) as i32;
            if m.hit.is_some() {
                // squashed: a splat
                let c = if m.kind == Kind::Duck { rgb(0xff, 0xe0, 0x66) } else if gold { rgb(0xf0, 0xbe, 0x4a) } else { TOMATO };
                fill(dc, x + w / 2 - k(16), y + h / 3 - k(6), k(32), k(8), c);
                fill(dc, x + w / 2 - k(8), y + h / 3 - k(12), k(16), k(6), c);
                fill(dc, x + w / 2 - k(20), y + h / 3 - k(14), k(4), k(4), c);
                fill(dc, x + w / 2 + k(16), y + h / 3 - k(16), k(4), k(4), c);
            } else {
                sprite(dc, art, x + (w - aw) / 2, top, p, &|ch| if gold && ch == b'R' { Some(rgb(0xf0, 0xbe, 0x4a)) } else { pet_color(ch) });
            }
        }
        // the hole
        fill(dc, x, y + h / 3, w, h * 2 / 3, rgb(0x3a, 0x2a, 0x22));
        fill(dc, x + k(4), y + h / 3 + k(4), w - k(8), k(8), rgb(0x1a, 0x12, 0x10));
        fill(dc, x, y + h - k(6), w, k(6), rgb(0x5c, 0xb8, 0x50));
    }
    // the pet watches from the corner, and cheers a good whack
    crate::arcade::hearts(dc, z, g.lives, LIVES);
    let clip = if g.over || g.cheer < 0.6 { Clip::Cheer } else { Clip::Stand };
    crate::arcade::pet_at(dc, z, pet, clip, if g.cheer < 0.6 { g.cheer } else { g.t.max(0.0) }, -1, (W as f32 - 40.0, GROUND as f32 + 26.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centre(i: usize) -> (f32, f32) {
        let r = hole_rect(i);
        (((r.left + r.right) / 2) as f32, (r.top + 10) as f32)
    }

    #[test]
    fn bugs_score_gold_scores_three_and_the_duck_costs_two() {
        let mut g = Game::new(1);
        g.t = 0.0;
        for (i, kind) in [(0, Kind::Bug), (1, Kind::Gold), (2, Kind::Duck)] {
            g.holes[i] = Some(Mole { kind, age: 0.2, life: 2.0, hit: None });
        }
        for i in 0..3 {
            let (x, y) = centre(i);
            g.click(x, y);
        }
        assert_eq!(g.score, 1 + 3 - 2);
        assert_eq!(g.hits, 2);
        let (x, y) = centre(0);
        assert!(g.click(x, y).is_empty(), "a squashed bug counts once");
    }

    #[test]
    fn bugs_that_get_away_cost_hearts_until_none_are_left() {
        let mut g = Game::new(2);
        let mut overs = 0;
        let mut seen = 0;
        while !g.over {
            overs += g.step(0.02).iter().filter(|e| **e == Sfx::Over).count();
            seen = seen.max(g.holes.iter().filter(|h| h.is_some()).count());
        }
        assert_eq!((overs, g.lives), (1, 0));
        assert!(seen >= 1 && seen <= 9);
        assert_eq!(g.score, 0, "nothing whacked, nothing won");
    }

    #[test]
    fn a_good_player_goes_on_as_long_as_they_like() {
        let mut g = Game::new(3);
        g.t = 0.0;
        for _ in 0..(200.0 / 0.02) as usize {
            // whack every bug the moment it shows
            for i in 0..9 {
                if g.holes[i].is_some_and(|m| m.kind != Kind::Duck && m.hit.is_none()) {
                    let r = hole_rect(i);
                    g.click(((r.left + r.right) / 2) as f32, (r.top + 10) as f32);
                }
            }
            g.step(0.02);
        }
        assert!(!g.over && g.lives == LIVES && g.score > 100, "score {}", g.score);
    }

    #[test]
    fn the_holes_fit_and_do_not_overlap() {
        for i in 0..9 {
            let a = hole_rect(i);
            assert!(a.left >= 4 && a.right <= W - 70 && a.top - 20 >= TITLE - 2 && a.bottom <= crate::arcade::H - 4, "hole {i}");
            for j in i + 1..9 {
                let b = hole_rect(j);
                assert!(a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top);
            }
        }
        for row in BUG.iter().chain(DUCK.iter()) {
            assert!(row.iter().all(|c| *c == b'.' || pet_color(*c).is_some()));
        }
    }
}
