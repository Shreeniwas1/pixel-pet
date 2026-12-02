//! Runner, one of the games (see arcade): the pet runs and the world comes at it. Jump the rocks
//! (twice in the air if needed), grab the food floating over them. Three hearts, faster and faster,
//! forty-five seconds.

use crate::arcade::{Sfx, GROUND, W};
use crate::prelude::*;

pub(crate) const SECS: f32 = 45.0;
const READY: f32 = 1.5;
/// Where the pet runs.
pub(crate) const X: f32 = 80.0;
const JUMP: f32 = 440.0;
const GRAVITY: f32 = 1350.0;
const ROCK_W: f32 = 18.0;
const ROCK_H: f32 = 15.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Thing {
    Rocks(u8), // one or two side by side
    Food(usize),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Obj {
    pub thing: Thing,
    pub x: f32,      // its left edge
    pub height: f32, // above the ground, of its bottom
}

pub(crate) struct Game {
    pub t: f32,
    pub y: f32, // the pet above the ground
    pub vy: f32,
    pub air_jumps: u8,
    pub things: Vec<Obj>,
    pub dist: f32,
    pub food: u32,
    pub lives: u8,
    pub hurt: f32, // seconds since the last knock; it cannot be hurt again for a moment
    pub over: bool,
    pub size: (f32, f32),
    foods: [usize; 3],
    gap: f32, // ground still to run before the next rocks
    seed: u32,
}

impl Game {
    pub fn new(size: (f32, f32), foods: [usize; 3], seed: u32) -> Game {
        Game { t: -READY, y: 0.0, vy: 0.0, air_jumps: 1, things: Vec::new(), dist: 0.0, food: 0, lives: 3, hurt: 9.0, over: false, size, foods, gap: 260.0, seed: seed | 1 }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn speed(&self) -> f32 {
        170.0 + 170.0 * (self.t / SECS).clamp(0.0, 1.0)
    }

    pub fn score(&self) -> i32 {
        (self.dist / 100.0) as i32 + self.food as i32 * 3
    }

    pub fn xp(&self) -> u32 {
        (self.score().max(0) as u32 / 15).min(10)
    }

    /// Jump, if it is on the ground or has a jump left in the air.
    pub fn jump(&mut self) {
        if self.over || self.t < 0.0 {
            return;
        }
        if self.y <= 0.0 {
            self.vy = JUMP;
        } else if self.air_jumps > 0 {
            self.air_jumps -= 1;
            self.vy = JUMP * 0.85;
        }
    }

    pub fn step(&mut self, dt: f32) -> Vec<Sfx> {
        let mut ev = Vec::new();
        if self.over {
            return ev;
        }
        self.t += dt;
        self.hurt += dt;
        if self.t < 0.0 {
            return ev;
        }
        if self.t >= SECS {
            self.over = true;
            ev.push(Sfx::Over);
            return ev;
        }
        // up and down
        self.vy -= GRAVITY * dt;
        self.y += self.vy * dt;
        if self.y <= 0.0 {
            self.y = 0.0;
            self.vy = 0.0;
            self.air_jumps = 1;
        }
        // the world comes at it
        let run = self.speed() * dt;
        self.dist += run;
        for o in self.things.iter_mut() {
            o.x -= run;
        }
        self.gap -= run;
        if self.gap <= 0.0 {
            let two = self.rnd() < 0.3 && self.t > 8.0;
            let x = W as f32 + 10.0;
            self.things.push(Obj { thing: Thing::Rocks(if two { 2 } else { 1 }), x, height: 0.0 });
            if self.rnd() < 0.5 {
                let f = self.foods[(self.rnd() * 3.0) as usize % 3];
                let h = 45.0 + 50.0 * self.rnd();
                self.things.push(Obj { thing: Thing::Food(f), x: x + 2.0, height: h });
            }
            self.gap = 190.0 + 200.0 * self.rnd() + if two { 40.0 } else { 0.0 };
        }
        // what it runs into
        let (pw, ph) = self.size;
        let (left, right) = (X - pw * 0.3, X + pw * 0.3);
        let (low, high) = (self.y, self.y + ph * 0.8);
        let mut kept = Vec::with_capacity(self.things.len());
        for o in std::mem::take(&mut self.things) {
            let (w, h) = match o.thing {
                Thing::Rocks(n) => (ROCK_W * n as f32, ROCK_H),
                Thing::Food(_) => (20.0, 20.0),
            };
            let touch = o.x < right && o.x + w > left && low < o.height + h && high > o.height;
            match o.thing {
                Thing::Rocks(_) if touch && self.hurt > 1.2 => {
                    self.hurt = 0.0;
                    self.lives = self.lives.saturating_sub(1);
                    ev.push(Sfx::Bad);
                    if self.lives == 0 {
                        self.over = true;
                        ev.push(Sfx::Over);
                    }
                    kept.push(o);
                }
                Thing::Food(_) if touch => {
                    self.food += 1;
                    ev.push(Sfx::Good);
                }
                _ if o.x + w < -20.0 => {}
                _ => kept.push(o),
            }
        }
        self.things = kept;
        ev
    }
}

pub(crate) unsafe fn draw(dc: HDC, z: f32, g: &Game, pet: &Pet) {
    let k = |v: f32| (v * z).round() as i32;
    let ground = GROUND as f32;
    // hills far away, moving slowly
    let hill = rig::mix(theme().ink, GREEN, 0.25);
    for i in 0..4 {
        let x = (i as f32 * 140.0 - (g.dist * 0.15) % 140.0) - 20.0;
        for step in 0..6 {
            let w = 110.0 - step as f32 * 16.0;
            fill(dc, k(x + step as f32 * 8.0), k(ground - 14.0 - step as f32 * 7.0), k(w), k(8.0), hill);
        }
    }
    // the ground runs by
    for i in 0..14 {
        let x = i as f32 * 32.0 - g.dist % 32.0;
        fill(dc, k(x), k(ground + 10.0), k(12.0), k(3.0), rgb(0x4c, 0x94, 0x4e));
    }
    let p = k(3.0).max(1);
    for o in &g.things {
        match o.thing {
            Thing::Rocks(n) => {
                for i in 0..n {
                    sprite(dc, &crate::catch::ROCK_ART, k(o.x + i as f32 * ROCK_W), k(ground - ROCK_H), p, &pet_color);
                }
            }
            Thing::Food(f) => {
                if let Some(food) = FOODS.get(f) {
                    let (fw, fh) = (food.grid[0].len() as i32 * p, food.grid.len() as i32 * p);
                    sprite(dc, food.grid, k(o.x + 10.0) - fw / 2, k(ground - o.height) - fh, p, &pet_color);
                }
            }
        }
    }
    // hearts
    for i in 0..3 {
        let c = if i < g.lives { TOMATO } else { theme().panel_light };
        sprite(dc, &HEART, k(10.0 + i as f32 * 20.0), k(40.0), k(2.0).max(1), &|ch| (ch == b'X').then_some(c));
    }
    // the pet, blinking for a moment after a knock
    if g.hurt > 1.2 || (g.hurt * 10.0) as i32 % 2 == 0 {
        let clip = if g.over && g.lives > 0 { Clip::Cheer } else if g.y > 0.0 { Clip::Walk } else { Clip::Run };
        crate::arcade::pet_at(dc, z, pet, clip, g.t.max(0.0), 1, (X, ground - g.y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new((40.0, 50.0), [0, 1, 2], 3);
        g.t = 0.0;
        g
    }

    #[test]
    fn a_rock_costs_a_heart_and_three_end_it() {
        let mut g = game();
        g.gap = 1e9;
        let mut hits = 0;
        for _ in 0..3 {
            g.things.push(Obj { thing: Thing::Rocks(1), x: X + 30.0, height: 0.0 });
            for _ in 0..200 {
                hits += g.step(0.01).iter().filter(|e| **e == Sfx::Bad).count();
            }
            g.things.clear();
        }
        assert_eq!(hits, 3);
        assert!(g.over && g.lives == 0);
    }

    #[test]
    fn jumping_in_time_clears_a_rock() {
        let mut g = game();
        g.gap = 1e9;
        g.things.push(Obj { thing: Thing::Rocks(1), x: X + 60.0, height: 0.0 });
        let mut bad = 0;
        for i in 0..200 {
            if i == 5 {
                g.jump();
            }
            bad += g.step(0.01).iter().filter(|e| **e == Sfx::Bad).count();
        }
        assert_eq!(bad, 0);
        assert_eq!(g.lives, 3);
    }

    #[test]
    fn it_can_jump_once_more_in_the_air_but_not_twice() {
        let mut g = game();
        g.jump();
        g.step(0.05);
        g.jump();
        let v = g.vy;
        g.step(0.01);
        g.jump();
        assert!(g.vy < v, "no third jump");
    }

    #[test]
    fn food_in_reach_is_eaten_and_counts() {
        let mut g = game();
        g.gap = 1e9;
        g.things.push(Obj { thing: Thing::Food(0), x: X + 20.0, height: 5.0 });
        for _ in 0..100 {
            g.step(0.01);
        }
        assert_eq!(g.food, 1);
        assert!(g.score() >= 3);
    }

    #[test]
    fn it_ends_by_itself_and_gets_faster() {
        let mut g = game();
        let s0 = g.speed();
        let mut overs = 0;
        // a pet that never gets hit: jump all the time and keep the rocks away
        while !g.over {
            g.things.retain(|o| !matches!(o.thing, Thing::Rocks(_)));
            overs += g.step(0.02).iter().filter(|e| **e == Sfx::Over).count();
        }
        assert_eq!(overs, 1);
        assert!(g.speed() > s0);
        assert!(g.xp() <= 10);
    }
}
