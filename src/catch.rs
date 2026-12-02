//! Catch, one of the games (see arcade): The pet's own food falls from the sky, the pet runs
//! under it (it follows the mouse, or the arrow keys), golden stars are worth three and rocks cost
//! two. Three hearts: food that lands on the ground costs one. It goes on, faster and faster, until
//! the last heart is gone.

use crate::prelude::*;
use crate::arcade::{GROUND, TITLE, W};

/// Seconds it takes to get to full speed (it goes on as long as there are hearts).
pub(crate) const RAMP: f32 = 90.0;
/// Hearts at the start.
pub(crate) const LIVES: u8 = 3;
/// Seconds of "ready" before it starts.
const READY: f32 = 1.5;
/// How big a dot of a falling thing is.
const DOT: i32 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Food(usize),
    Star,
    Rock,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Drop {
    pub kind: Kind,
    pub x: f32,
    pub y: f32, // its bottom
    pub vy: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Ev {
    Caught(Kind),
    Missed,
    Over,
}

pub(crate) struct Game {
    pub t: f32, // seconds since it began, negative while getting ready
    pub x: f32, // the pet's middle
    pub target: f32,
    pub drops: Vec<Drop>,
    pub score: i32,
    pub caught: u32,
    pub lives: u8,
    pub next: f32, // seconds to the next drop
    pub over: bool,
    pub facing: i32,
    pub moving: f32,  // how fast it is going, 0..1
    pub ate: f32,     // seconds since it caught something good
    pub hurt: f32,    // seconds since a rock
    pub size: (f32, f32), // the pet, width and height in layout units
    pub foods: [usize; 3],
    seed: u32,
}

impl Game {
    pub fn new(size: (f32, f32), foods: [usize; 3], seed: u32) -> Game {
        Game { t: -READY, x: W as f32 / 2.0, target: W as f32 / 2.0, drops: Vec::new(), score: 0, caught: 0, lives: LIVES, next: 0.3, over: false, facing: 1, moving: 0.0, ate: 9.0, hurt: 9.0, size, foods, seed: seed | 1 }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// How far into the game, 0..1 (it speeds up).
    fn pace(&self) -> f32 {
        (self.t / RAMP).clamp(0.0, 1.0)
    }

    /// Move the game on by `dt` seconds.
    pub fn step(&mut self, dt: f32) -> Vec<Ev> {
        let mut ev = Vec::new();
        if self.over {
            return ev;
        }
        self.t += dt;
        self.ate += dt;
        self.hurt += dt;
        // the pet runs to where it is told, quickly but not at once
        let half = self.size.0 / 2.0;
        self.target = self.target.clamp(half + 4.0, W as f32 - half - 4.0);
        let gap = self.target - self.x;
        let most = 300.0 * dt;
        let go = gap.clamp(-most, most);
        self.x += go;
        if go.abs() > 0.2 {
            self.facing = if go > 0.0 { 1 } else { -1 };
        }
        self.moving = (go.abs() / most.max(1e-6)).min(1.0);
        if self.t < 0.0 {
            return ev;
        }
        // something new falls now and then, more often as it goes on
        self.next -= dt;
        if self.next <= 0.0 {
            let p = self.pace();
            self.next = 0.95 - 0.5 * p + 0.25 * self.rnd();
            let r = self.rnd();
            let kind = if r < 0.1 { Kind::Star } else if r < 0.1 + 0.08 + 0.07 * p { Kind::Rock } else { Kind::Food(self.foods[(self.rnd() * 3.0) as usize % 3]) };
            let x = 16.0 + self.rnd() * (W as f32 - 32.0);
            let vy = 70.0 + 90.0 * p + 40.0 * self.rnd();
            self.drops.push(Drop { kind, x, y: TITLE as f32, vy });
        }
        // the ones that reach the pet's mouth are caught; the ones that reach the ground are lost
        let (px, (pw, ph)) = (self.x, self.size);
        let ground = GROUND as f32;
        let mut kept = Vec::with_capacity(self.drops.len());
        for mut d in std::mem::take(&mut self.drops) {
            d.y += d.vy * dt;
            let low = ground - ph * 0.25;
            let high = ground - ph * 0.95;
            if d.y >= high && d.y <= low && (d.x - px).abs() < pw / 2.0 + 6.0 {
                match d.kind {
                    Kind::Rock => {
                        self.score -= 2;
                        self.hurt = 0.0;
                    }
                    Kind::Star => {
                        self.score += 3;
                        self.caught += 1;
                        self.ate = 0.0;
                    }
                    Kind::Food(_) => {
                        self.score += 1;
                        self.caught += 1;
                        self.ate = 0.0;
                    }
                }
                ev.push(Ev::Caught(d.kind));
            } else if d.y > ground + 2.0 {
                // food on the ground costs a heart (a star or a rock does not)
                if matches!(d.kind, Kind::Food(_)) && !self.over {
                    self.lives = self.lives.saturating_sub(1);
                    self.hurt = 0.0;
                    ev.push(Ev::Missed);
                    if self.lives == 0 {
                        self.over = true;
                        ev.push(Ev::Over);
                    }
                }
            } else {
                kept.push(d);
            }
        }
        self.drops = kept;
        ev
    }

    /// Experience for a finished game.
    pub fn xp(&self) -> u32 {
        (self.score.max(0) as u32 / 3).min(10)
    }
}

// ---- pictures ----

const STAR: [&[u8]; 7] = [b"...K...", b"..KYK..", b"KKKYKKK", b"KYYYYYK", b".KYYYK.", b"KYKKKYK", b"KK...KK"];
pub(crate) const ROCK_ART: [&[u8]; 5] = [b".KKKK.", b"KVVVnK", b"KVnVVK", b"KnVVnK", b".KKKK."];

fn art(k: Kind) -> &'static [&'static [u8]] {
    match k {
        Kind::Food(i) => FOODS.get(i).map_or(&STAR[..], |f| f.grid),
        Kind::Star => &STAR,
        Kind::Rock => &ROCK_ART,
    }
}

// ---- drawing ----

/// What is on the field: the falling things and the pet.
pub(crate) unsafe fn draw(dc: HDC, z: f32, g: &Game, pet: &Pet) {
    let k = |v: i32| (v as f32 * z).round() as i32;
    let p = k(DOT).max(1);
    for d in &g.drops {
        let a = art(d.kind);
        let (aw, ah) = (a[0].len() as i32 * p, a.len() as i32 * p);
        sprite(dc, a, k(d.x as i32) - aw / 2, k(d.y as i32) - ah, p, &pet_color);
    }
    let (clip, t) = if g.over {
        (Clip::Cheer, g.t)
    } else if g.hurt < 0.5 {
        (Clip::Flinch, g.hurt)
    } else if g.ate < 0.35 {
        (Clip::Eat, 0.3 + g.ate)
    } else if g.moving > 0.5 {
        (Clip::Run, g.t)
    } else if g.moving > 0.05 {
        (Clip::Walk, g.t)
    } else {
        (Clip::Stand, g.t.max(0.0))
    };
    arcade::hearts(dc, z, g.lives, LIVES);
    arcade::pet_at(dc, z, pet, clip, t.max(0.0), g.facing, (g.x, GROUND as f32));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        Game::new((40.0, 50.0), [0, 1, 2], 42)
    }

    #[test]
    fn it_goes_on_until_three_foods_are_missed_and_ends_once() {
        let mut g = game();
        g.target = -999.0; // catch nothing
        let mut overs = 0;
        let mut missed = 0;
        let mut t = 0.0;
        while t < 600.0 && !g.over {
            let ev = g.step(0.02);
            overs += ev.iter().filter(|e| **e == Ev::Over).count();
            missed += ev.iter().filter(|e| **e == Ev::Missed).count();
            t += 0.02;
        }
        assert_eq!((overs, missed, g.lives), (1, 3, 0));
        assert!(g.over);
        assert!(g.step(0.02).is_empty(), "nothing happens after the end");
        // and a good player is not stopped by a clock
        let mut g = game();
        g.t = 0.0;
        for _ in 0..(200.0 / 0.02) as usize {
            g.drops.retain(|d| !matches!(d.kind, Kind::Food(_)));
            g.step(0.02);
        }
        assert!(!g.over && g.t > 190.0);
    }

    #[test]
    fn standing_under_food_catches_it_and_a_rock_costs_two() {
        let mut g = game();
        g.t = 0.0;
        g.next = 99.0;
        g.drops.push(Drop { kind: Kind::Food(0), x: g.x, y: TITLE as f32, vy: 120.0 });
        let mut got = Vec::new();
        for _ in 0..300 {
            got.extend(g.step(0.02));
        }
        assert_eq!(got, vec![Ev::Caught(Kind::Food(0))]);
        assert_eq!((g.score, g.caught), (1, 1));
        g.drops.push(Drop { kind: Kind::Rock, x: g.x, y: TITLE as f32, vy: 120.0 });
        for _ in 0..300 {
            g.step(0.02);
        }
        assert_eq!(g.score, -1);
        assert_eq!(g.xp(), 0, "no experience below nothing");
    }

    #[test]
    fn food_away_from_the_pet_is_missed() {
        let mut g = game();
        g.t = 0.0;
        g.next = 99.0;
        g.drops.push(Drop { kind: Kind::Star, x: 20.0, y: TITLE as f32, vy: 150.0 });
        g.target = W as f32 - 30.0;
        let mut got = Vec::new();
        for _ in 0..300 {
            got.extend(g.step(0.02));
        }
        assert!(got.is_empty(), "a missed star costs nothing: {got:?}");
        assert_eq!((g.score, g.lives), (0, LIVES));
        g.drops.push(Drop { kind: Kind::Food(1), x: 20.0, y: TITLE as f32, vy: 150.0 });
        let mut got = Vec::new();
        for _ in 0..300 {
            got.extend(g.step(0.02));
        }
        assert_eq!(got, vec![Ev::Missed]);
        assert_eq!(g.lives, LIVES - 1);
    }

    #[test]
    fn the_pet_follows_but_stays_inside() {
        let mut g = game();
        g.target = -500.0;
        for _ in 0..200 {
            g.step(0.02);
        }
        assert!(g.x >= 20.0 && g.facing == -1);
        g.target = 5000.0;
        for _ in 0..200 {
            g.step(0.02);
        }
        assert!(g.x <= W as f32 - 20.0 && g.facing == 1);
    }

    #[test]
    fn playing_well_gives_some_experience_but_not_too_much() {
        let mut g = game();
        g.score = 12;
        assert_eq!(g.xp(), 4);
        g.score = 300;
        assert_eq!(g.xp(), 10);
    }

    #[test]
    fn it_gets_busier_as_it_goes_on() {
        let mut early = 0;
        let mut late = 0;
        let mut g = game();
        g.t = 0.0;
        g.target = -999.0; // catch nothing, just count
        g.lives = u8::MAX;
        while g.t < RAMP - 0.1 {
            let before = g.drops.len();
            g.step(0.02);
            if g.drops.len() > before {
                if g.t < 20.0 { early += 1 } else if g.t > RAMP - 20.0 { late += 1 }
            }
        }
        assert!(late > early, "{early} early, {late} late");
        for k in [Kind::Food(0), Kind::Star, Kind::Rock] {
            assert!(art(k).iter().all(|r| r.len() == art(k)[0].len() && r.iter().all(|c| *c == b'.' || pet_color(*c).is_some())));
        }
    }
}
