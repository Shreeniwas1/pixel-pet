//! Memory, one of the games (see arcade): twelve cards face down, six pairs of foods. Turn two; a
//! pair stays up. Clear the board and a new one is dealt, with more time on the clock: it goes on
//! as long as the clock does.

use crate::arcade::{Sfx, TITLE, W};
use crate::prelude::*;

/// Seconds on the clock at the start, and added for each board cleared.
pub(crate) const SECS: f32 = 60.0;
pub(crate) const MORE: f32 = 30.0;
const READY: f32 = 1.0;
pub(crate) const COLS: i32 = 4;
#[cfg_attr(not(test), allow(dead_code))] // the layout fills the rows from the card count
pub(crate) const ROWS: i32 = 3;
const CW: i32 = 66;
const CH: i32 = 70;
const GAP: i32 = 10;
/// How long two that do not match stay up.
const PEEK: f32 = 0.8;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Card {
    pub food: usize,
    pub up: bool,
    pub done: bool,
}

pub(crate) struct Game {
    pub t: f32,
    pub cards: Vec<Card>,
    pub open: Vec<usize>, // turned up and waiting: one, or two that did not match
    pub wait: f32,
    pub pairs: u32,
    pub moves: u32,
    pub over: bool,
    pub bonus: i32,
    pub boards: u32, // cleared
    pub clock: f32,  // seconds there are in all, so far
    foods: [usize; 3],
    seed: u32,
}

/// Where card `i` is, in layout units.
pub(crate) fn card_rect(i: usize) -> RECT {
    let (c, r) = (i as i32 % COLS, i as i32 / COLS);
    let x0 = (W - (COLS * CW + (COLS - 1) * GAP)) / 2;
    rc(x0 + c * (CW + GAP), TITLE + 16 + r * (CH + GAP), CW, CH)
}

impl Game {
    pub fn new(foods: [usize; 3], seed: u32) -> Game {
        let mut g = Game { t: -READY, cards: Vec::new(), open: Vec::new(), wait: 0.0, pairs: 0, moves: 0, over: false, bonus: 0, boards: 0, clock: SECS, foods, seed: seed | 1 };
        g.deal();
        g
    }

    /// Seconds left on the clock.
    pub fn left(&self) -> f32 {
        (self.clock - self.t.max(0.0)).max(0.0)
    }

    /// A new board: six foods, each twice, shuffled; the pet's own three first, then others.
    fn deal(&mut self) {
        let foods = self.foods;
        self.seed = self.seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453) | 1;
        let mut seed = self.seed;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as usize
        };
        let mut kinds: Vec<usize> = Vec::new();
        for f in foods {
            if !kinds.contains(&f) && f < FOODS.len() {
                kinds.push(f);
            }
        }
        while kinds.len() < 6 {
            let f = rnd() % FOODS.len();
            if !kinds.contains(&f) {
                kinds.push(f);
            }
        }
        let mut cards: Vec<Card> = kinds.iter().flat_map(|&f| [Card { food: f, up: false, done: false }; 2]).collect();
        for i in (1..cards.len()).rev() {
            cards.swap(i, rnd() % (i + 1));
        }
        self.cards = cards;
        self.open.clear();
    }

    pub fn score(&self) -> i32 {
        self.pairs as i32 * 10 + self.bonus
    }

    pub fn xp(&self) -> u32 {
        (self.score().max(0) as u32 / 7).min(10)
    }

    /// A click at (x, y), in layout units.
    pub fn click(&mut self, x: f32, y: f32) -> Vec<Sfx> {
        let mut ev = Vec::new();
        if self.over || self.t < 0.0 || self.wait > 0.0 {
            return ev;
        }
        let Some(i) = (0..self.cards.len()).find(|&i| contains(&card_rect(i), x as i32, y as i32)) else { return ev };
        if self.cards[i].up || self.cards[i].done {
            return ev;
        }
        self.cards[i].up = true;
        self.open.push(i);
        if self.open.len() == 2 {
            self.moves += 1;
            let (a, b) = (self.open[0], self.open[1]);
            if self.cards[a].food == self.cards[b].food {
                self.cards[a].done = true;
                self.cards[b].done = true;
                self.open.clear();
                self.pairs += 1;
                ev.push(Sfx::Good);
                if self.cards.iter().all(|c| c.done) {
                    // the board is clear: a bonus, more time, and a new board
                    self.boards += 1;
                    self.bonus += 20;
                    self.clock += MORE;
                    ev.push(Sfx::Great);
                    self.deal();
                }
            } else {
                self.wait = PEEK;
            }
        }
        ev
    }

    pub fn step(&mut self, dt: f32) -> Vec<Sfx> {
        let mut ev = Vec::new();
        if self.over {
            return ev;
        }
        self.t += dt;
        if self.wait > 0.0 {
            self.wait -= dt;
            if self.wait <= 0.0 {
                for i in self.open.drain(..) {
                    self.cards[i].up = false;
                }
            }
        }
        if self.t >= self.clock {
            self.over = true;
            ev.push(Sfx::Over);
        }
        ev
    }
}

pub(crate) unsafe fn draw(dc: HDC, z: f32, g: &Game) {
    let k = |v: i32| (v as f32 * z).round() as i32;
    for (i, c) in g.cards.iter().enumerate() {
        let r = card_rect(i);
        let r = rc(k(r.left), k(r.top), k(CW), k(CH));
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let edge = if c.done { GREEN } else if c.up { UP_BLUE } else { theme().panel_edge };
        fill(dc, r.left, r.top, w, h, edge);
        if c.up || c.done {
            fill(dc, r.left + k(3), r.top + k(3), w - k(6), h - k(6), CREAM);
            if let Some(f) = FOODS.get(c.food) {
                let p = k(4).max(1);
                let (fw, fh) = (f.grid[0].len() as i32 * p, f.grid.len() as i32 * p);
                sprite(dc, f.grid, r.left + (w - fw) / 2, r.top + (h - fh) / 2, p, &pet_color);
            }
        } else {
            // the back: a little pattern
            fill(dc, r.left + k(3), r.top + k(3), w - k(6), h - k(6), theme().accent);
            for yy in 0..5 {
                for xx in 0..4 {
                    if (xx + yy) % 2 == 0 {
                        fill(dc, r.left + k(9 + xx * 13), r.top + k(10 + yy * 12), k(5), k(5), rig::mix(theme().accent, CREAM, 0.35));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centre(i: usize) -> (f32, f32) {
        let r = card_rect(i);
        (((r.left + r.right) / 2) as f32, ((r.top + r.bottom) / 2) as f32)
    }

    #[test]
    fn six_pairs_shuffled_and_all_cards_fit() {
        let g = Game::new([0, 1, 2], 5);
        assert_eq!(g.cards.len() as i32, COLS * ROWS);
        for c in &g.cards {
            assert_eq!(g.cards.iter().filter(|d| d.food == c.food).count(), 2);
        }
        for i in 0..12 {
            let r = card_rect(i);
            assert!(r.left >= 4 && r.right <= W - 4 && r.top >= TITLE && r.bottom <= crate::arcade::H - 4, "card {i}");
        }
    }

    #[test]
    fn a_pair_stays_and_a_miss_turns_back() {
        let mut g = Game::new([0, 1, 2], 9);
        g.t = 0.0;
        let a = 0;
        let same = (1..12).find(|&i| g.cards[i].food == g.cards[a].food).unwrap();
        let other = (1..12).find(|&i| g.cards[i].food != g.cards[a].food).unwrap();
        let (x, y) = centre(a);
        g.click(x, y);
        let (x, y) = centre(other);
        g.click(x, y);
        assert!(g.cards[other].up);
        g.step(PEEK + 0.1);
        assert!(!g.cards[a].up && !g.cards[other].up, "turned back");
        let (x, y) = centre(a);
        g.click(x, y);
        let (x, y) = centre(same);
        assert_eq!(g.click(x, y), vec![Sfx::Good]);
        assert!(g.cards[a].done && g.cards[same].done);
        assert_eq!((g.pairs, g.moves), (1, 2));
    }

    #[test]
    fn clearing_a_board_deals_another_with_more_time() {
        let mut g = Game::new([0, 1, 2], 11);
        g.t = 10.0;
        for board in 1..=3 {
            let mut cleared = false;
            for i in 0..12 {
                if g.cards[i].done {
                    continue;
                }
                let j = (0..12).find(|&j| j != i && g.cards[j].food == g.cards[i].food).unwrap();
                let (x, y) = centre(i);
                g.click(x, y);
                let (x, y) = centre(j);
                if g.click(x, y).contains(&Sfx::Great) {
                    cleared = true;
                    break; // a new board is down
                }
            }
            assert!(cleared && !g.over, "board {board}");
            assert_eq!(g.boards, board);
            assert!(g.cards.iter().all(|c| !c.done && !c.up), "a fresh board");
        }
        assert_eq!(g.clock, SECS + 3.0 * MORE);
        assert_eq!(g.score(), 18 * 10 + 3 * 20);
        assert_eq!(g.xp(), 10);
        // and when the clock runs out, it ends
        let left = g.left();
        assert!(g.step(left + 0.1).contains(&Sfx::Over) && g.over);
    }
}
