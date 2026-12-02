//! Animation: what a pet's body looks like at any moment of any act. Pure maths, no Win32, so a
//! contributor can add an act by adding one match arm. Lengths are in sprite cells, angles in
//! degrees, time in seconds; everything is described for a pet facing right.

use crate::prelude::*;
use std::f32::consts::TAU;

/// Everything a pet can be seen doing.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Clip {
    // what the mood asks for (loops)
    Stand,
    Sleep,
    Cheer,
    Love,
    Stretch,
    Tired,
    Sad,
    // moving about
    Walk,
    Run,
    Pull,
    Held,
    Fall,
    Land,
    Boing,
    // what was done to it
    Flinch,
    Dizzy,
    Angry,
    Eat,
    // small acts everyone does
    Look,
    Wave,
    Dance,
    Hop,
    Yawn,
    Sneeze,
    Sit,
    Spin,
    Hungry,
    // one character's own acts
    Groom,
    Wag,
    Pounce,
    Jiggle,
    Phone,
    Sip,
    Backflip,
    Rev,
    Drift,
    Honk,
    Glitch,
    Slide,
    Roar,
    Spook,
    Loop,
    Vanish,
    Float,
    Hops,
    Tongue,
    Beam,
    Wheelie,
    // powers (powers.rs)
    Blast,
    Soar,
    Flare,
    Punch,
    Storm,
    Stomp,
    Zap,
    Swing,
    Hang,
    Line,
    Portal,
    Levitate,
    Pulse,
    Fade,
    Shrink,
    Giant,
    Slice,
    Reach,
    Bloom,
    Lull,
    Doubles,
    Moonrise,
    BigFist,
    Kneel,
    Echo,
    Dash,
    Spikes,
    Bubble,
    Orbit,
    Blaze,
    Surf,
    Limbs,
    Lob,
    Flick,
    /// a move that came in a pack (pack.rs)
    Own(u16),
    // on a line that reaches across the screen (web.rs)
    Swinging,
    Zipping,
    Hanging,
    // getting about with powers, and falling (rescue.rs)
    Flying,
    Vault,
    Brace,
    Dangling,
    Warping,
    SuperLand,
    // to music
    Groove,
    Headbang,
    Disco,
    // at work
    Type,
    Think,
    Read, // a focus round: reads, and looks up now and then
    Meditate, // guided breathing: sits with eyes closed and breathes with you
    // how the PC is doing
    Hot,
    Low,
    Charge,
    // between monitors
    Climb,
    Glide,
    // in the air without falling: a pet that hovers (UFO, ghost), and one that floats (astronaut)
    Hovering,
    Floating,
}

/// Small acts for anything with arms and legs, and for the machines.
pub(crate) const COMMON: &[Clip] = &[Clip::Look, Clip::Wave, Clip::Dance, Clip::Hop, Clip::Yawn, Clip::Sneeze, Clip::Sit, Clip::Spin];
/// Moves for when music is playing.
pub(crate) const DANCES: &[Clip] = &[Clip::Groove, Clip::Disco, Clip::Dance, Clip::Headbang, Clip::Groove, Clip::Spin];
pub(crate) const DANCES_MACHINE: &[Clip] = &[Clip::Groove, Clip::Dance, Clip::Headbang];
pub(crate) const COMMON_MACHINE: &[Clip] = &[Clip::Look, Clip::Hop, Clip::Dance, Clip::Sneeze];

/// The moves a pack may ask for by name.
pub(crate) const ACTS: &[(&str, Clip)] = &[
    ("look", Clip::Look), ("wave", Clip::Wave), ("dance", Clip::Dance), ("hop", Clip::Hop), ("yawn", Clip::Yawn), ("sneeze", Clip::Sneeze), ("sit", Clip::Sit), ("spin", Clip::Spin),
    ("groove", Clip::Groove), ("headbang", Clip::Headbang), ("disco", Clip::Disco), ("type", Clip::Type), ("think", Clip::Think), ("read", Clip::Read), ("meditate", Clip::Meditate), ("groom", Clip::Groom), ("wag", Clip::Wag),
    ("pounce", Clip::Pounce), ("jiggle", Clip::Jiggle), ("phone", Clip::Phone), ("sip", Clip::Sip), ("backflip", Clip::Backflip), ("rev", Clip::Rev), ("drift", Clip::Drift),
    ("honk", Clip::Honk), ("glitch", Clip::Glitch), ("slide", Clip::Slide), ("roar", Clip::Roar), ("spook", Clip::Spook), ("loop", Clip::Loop), ("vanish", Clip::Vanish),
    ("float", Clip::Float), ("hops", Clip::Hops), ("tongue", Clip::Tongue), ("scan", Clip::Beam), ("wheelie", Clip::Wheelie),
    ("blast", Clip::Blast), ("soar", Clip::Soar), ("flare", Clip::Flare), ("punch", Clip::Punch), ("storm", Clip::Storm), ("stomp", Clip::Stomp), ("zap", Clip::Zap),
    ("swing", Clip::Swing), ("hang", Clip::Hang), ("line", Clip::Line), ("portal", Clip::Portal), ("levitate", Clip::Levitate), ("pulse", Clip::Pulse), ("fade", Clip::Fade),
    ("shrink", Clip::Shrink), ("giant", Clip::Giant), ("slice", Clip::Slice), ("reach", Clip::Reach), ("bloom", Clip::Bloom), ("lull", Clip::Lull), ("doubles", Clip::Doubles),
    ("moonrise", Clip::Moonrise), ("big-fist", Clip::BigFist), ("kneel", Clip::Kneel), ("echo", Clip::Echo), ("dash", Clip::Dash), ("spikes", Clip::Spikes), ("bubble", Clip::Bubble),
    ("orbit", Clip::Orbit), ("blaze", Clip::Blaze), ("surf", Clip::Surf), ("limbs", Clip::Limbs), ("lob", Clip::Lob), ("flick", Clip::Flick),
];

impl Clip {
    pub fn named(name: &str) -> Option<Clip> {
        ACTS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
    }

    /// Seconds it lasts, or None for something that goes on until it is stopped.
    pub fn secs(self) -> Option<f32> {
        if let Some(s) = powers::secs(self) {
            return Some(s);
        }
        Some(match self {
            Clip::Stand | Clip::Sleep | Clip::Cheer | Clip::Love | Clip::Stretch | Clip::Tired | Clip::Sad => return None,
            Clip::Walk | Clip::Run | Clip::Pull | Clip::Held | Clip::Fall | Clip::Climb | Clip::Glide | Clip::Swinging | Clip::Zipping | Clip::Hanging => return None,
            Clip::Flying | Clip::Vault | Clip::Brace | Clip::Dangling | Clip::Warping => return None,
            Clip::Hovering | Clip::Floating => return None,
            Clip::SuperLand => 1.1,
            Clip::Type => 6.0,
            Clip::Read | Clip::Meditate => READ_LEN,
            Clip::Think => 3.6,
            Clip::Hot => 4.0,
            Clip::Low => 3.5,
            Clip::Charge => 1.8,
            Clip::Groove => 4.0,
            Clip::Headbang => 3.0,
            Clip::Disco => 4.0,
            Clip::Land => 0.45,
            Clip::Boing => 0.9,
            Clip::Flinch => 0.5,
            Clip::Dizzy => 3.0,
            Clip::Angry => 1.6,
            Clip::Eat => 2.4,
            Clip::Look => 2.6,
            Clip::Wave => 1.8,
            Clip::Dance => 3.6,
            Clip::Hop => 1.4,
            Clip::Yawn => 2.2,
            Clip::Sneeze => 1.6,
            Clip::Sit => 5.0,
            Clip::Spin => 1.6,
            Clip::Hungry => 3.0,
            Clip::Groom => 3.2,
            Clip::Wag => 2.4,
            Clip::Pounce => 1.5,
            Clip::Jiggle => 2.0,
            Clip::Phone => 4.5,
            Clip::Sip => 3.6,
            Clip::Backflip => 1.3,
            Clip::Rev => 2.0,
            Clip::Drift => 2.2,
            Clip::Honk => 1.2,
            Clip::Glitch => 1.6,
            Clip::Slide => 2.0,
            Clip::Roar => 2.0,
            Clip::Spook => 2.4,
            Clip::Loop => 1.8,
            Clip::Vanish => 1.8,
            Clip::Float => 4.0,
            Clip::Hops => 1.8,
            Clip::Tongue => 1.8,
            Clip::Beam => 2.2,
            Clip::Wheelie => 2.0,
            _ => 2.0,
        })
    }

    /// Cells per second it travels forward by itself at this moment.
    pub fn travel(self, t: f32) -> f32 {
        match self {
            Clip::Slide if (0.35..1.7).contains(&t) => 34.0 * (1.0 - (t - 0.35) / 1.5),
            Clip::Hops if (t * 2.0).fract() < 0.7 => 14.0,
            Clip::Pounce if (0.6..0.95).contains(&t) => 30.0,
            Clip::Drift => 22.0,
            Clip::Wheelie if t < 1.7 => 12.0,
            _ => powers::travel(self, t),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Eyes {
    Open,
    Half,
    Closed,
    Happy,
    Wide,
    Angry,
    Dizzy,
}

/// Something held in front of the pet.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Prop {
    None,
    Phone,
    Cup,
    Food(usize, f32), // which food, how much of it is gone (0..1)
    Tongue(f32),      // how far it is out (0..1)
    Beam(f32),
    Umbrella,
    Ball,
    Laptop(f32), // how brightly the screen flickers
    Book(f32),   // how far a page is turned (0 = lying open)
}

/// One moment of one act.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Rig {
    pub dx: f32,
    pub dy: f32, // up is positive
    pub sx: f32,
    pub sy: f32,
    pub shear: f32,
    pub rot: f32,
    pub pivot: f32, // height the body turns about: 0 = feet, 1 = top
    pub legs: [(f32, f32); 2], // each foot: forward, lifted
    pub crouch: f32,           // 0 standing .. 1 legs tucked away
    pub arms: [f32; 2],        // 0 hanging, 90 straight out, 180 up (back arm, front arm)
    pub arms_front: bool,      // drawn over the face, bent towards it
    pub head: (f32, f32),
    pub eyes: Eyes,
    pub look: f32,  // -1..1
    pub turn: f32,  // 0 facing us .. 1 turned to walk
    pub mouth: f32, // 0 shut .. 1 wide open
    pub tail: f32,  // sideways swing, -1..1
    pub wheel: f32, // turn, in degrees
    pub hem: f32,   // phase of a ghost's hem
    pub alpha: f32,
    pub red: f32, // 0..1
    pub glitch: u32,
    pub prop: Prop,
    pub hat: usize,
    pub scarf: bool, // it is winter
    pub fx: Fx,
    pub aura: f32,   // a glow around it
    pub reach: f32,  // arm length, 1 = its own
    pub wing: f32,   // wings and cape spread, 0..1
    pub clones: f32, // see-through copies beside it
    pub gone: bool,  // the tool or shield is not in its hands
}

impl Rig {
    pub const REST: Rig = Rig {
        dx: 0.0,
        dy: 0.0,
        sx: 1.0,
        sy: 1.0,
        shear: 0.0,
        rot: 0.0,
        pivot: 0.0,
        legs: [(0.0, 0.0); 2],
        crouch: 0.0,
        arms: [10.0; 2],
        arms_front: false,
        head: (0.0, 0.0),
        eyes: Eyes::Open,
        look: 0.0,
        turn: 0.0,
        mouth: 0.0,
        tail: 0.0,
        wheel: 0.0,
        hem: 0.0,
        alpha: 1.0,
        red: 0.0,
        glitch: 0,
        prop: Prop::None,
        hat: 0,
        scarf: false,
        fx: Fx::None,
        aura: 0.0,
        reach: 1.0,
        wing: 0.0,
        clones: 0.0,
        gone: false,
    };

    pub fn squash(&mut self, sy: f32) {
        self.sy *= sy;
        self.sx /= sy.max(0.3).sqrt();
    }

    /// Part of the way from `self` to `to` (k 0..1): how one act melts into the next instead of
    /// snapping. What cannot be in between (eyes, props, effects) is already the new act's.
    pub fn mix(&self, to: &Rig, k: f32) -> Rig {
        let k = k.clamp(0.0, 1.0);
        let l = |a: f32, b: f32| a + (b - a) * k;
        // turn the short way round: a spin that ended at 350 degrees comes back by 10, not 350
        let turn = (to.rot - self.rot + 180.0).rem_euclid(360.0) - 180.0;
        let foot = |a: (f32, f32), b: (f32, f32)| (l(a.0, b.0), l(a.1, b.1));
        Rig {
            dx: l(self.dx, to.dx),
            dy: l(self.dy, to.dy),
            sx: l(self.sx, to.sx),
            sy: l(self.sy, to.sy),
            shear: l(self.shear, to.shear),
            rot: to.rot - turn * (1.0 - k),
            pivot: l(self.pivot, to.pivot),
            legs: [foot(self.legs[0], to.legs[0]), foot(self.legs[1], to.legs[1])],
            crouch: l(self.crouch, to.crouch),
            arms: [l(self.arms[0], to.arms[0]), l(self.arms[1], to.arms[1])],
            head: foot(self.head, to.head),
            look: l(self.look, to.look),
            turn: l(self.turn, to.turn),
            mouth: l(self.mouth, to.mouth),
            tail: l(self.tail, to.tail),
            alpha: l(self.alpha, to.alpha),
            red: l(self.red, to.red),
            aura: l(self.aura, to.aura),
            reach: l(self.reach, to.reach),
            wing: l(self.wing, to.wing),
            clones: l(self.clones, to.clones),
            ..*to
        }
    }
}

/// How long one act takes to melt into the next.
pub(crate) const BLEND: f32 = 0.18;

/// Smooth start and end: 0..1 to 0..1.
pub(crate) fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A number from 0 to 1 that is the same for the same `n` and looks random.
fn chance(n: f32) -> f32 {
    let mut h = (n as i32 as u32).wrapping_mul(2654435761) ^ 0x9E37_79B9;
    h ^= h >> 15;
    h = h.wrapping_mul(2246822519);
    h ^= h >> 13;
    (h & 0xFFFF) as f32 / 65535.0
}

/// What the physics adds: how the body is being swung, stretched or spun.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Push {
    pub pull: (f32, f32), // how far it is pulled, in body heights (x to its right, y up)
    pub swing: f32,       // degrees while dangling
    pub spin: f32,        // degrees while flying
    pub hit: f32,         // -1 hit from its right .. 1 hit from its left
    pub food: usize,
    pub beat: f32, // 1 on the beat of the music, fading to 0
    pub tilt: f32, // degrees, nose down, on a ramp
}

impl Push {
    pub const NONE: Push = Push { pull: (0.0, 0.0), swing: 0.0, spin: 0.0, hit: 1.0, food: 0, beat: 0.0, tilt: 0.0 };
}

fn osc(t: f32, hz: f32) -> f32 {
    (t * hz * TAU).sin()
}

/// 0 at the ends of the act, 1 in the middle, with smooth edges `e` seconds long.
fn ease(t: f32, len: f32, e: f32) -> f32 {
    let k = (t / e).min((len - t) / e).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A jump that starts at `t0` and lasts `len`: height 0..1.
fn arc(t: f32, t0: f32, len: f32) -> f32 {
    let k = (t - t0) / len;
    if (0.0..=1.0).contains(&k) {
        4.0 * k * (1.0 - k)
    } else {
        0.0
    }
}

/// How long one reading lasts; a focus round that is longer simply starts it again.
pub(crate) const READ_LEN: f32 = 3600.0;
/// Every so long it looks up to see that you are still at it.
const READ_CYCLE: f32 = 20.0;

/// Where in its reading the pet is: (looking up 0..1, page turned 0..1, sitting down 0..1).
/// Each part holds still most of the time, so nothing needs drawing between the moves.
pub(crate) fn reading(t: f32) -> (f32, f32, f32) {
    let c = t % READ_CYCLE;
    let ramp = |from: f32, len: f32| ((c - from) / len).clamp(0.0, 1.0);
    let up = ramp(12.0, 0.3) - ramp(13.8, 0.3);
    let page = if (17.0..17.6).contains(&c) { ramp(17.0, 0.6) } else { 0.0 };
    (up, page, (t / 0.8).min(1.0))
}

/// One breath: in for 4 seconds, hold for 4, out for 6.
pub(crate) const BREATH: f32 = 14.0;

/// Where in its breath it is: (how full, 0..1; 0 breathing in, 1 holding, 2 breathing out).
pub(crate) fn breath(t: f32) -> (f32, u8) {
    let c = t % BREATH;
    if c < 4.0 {
        let k = c / 4.0;
        (k * k * (3.0 - 2.0 * k), 0)
    } else if c < 8.0 {
        (1.0, 1)
    } else {
        let k = (c - 8.0) / 6.0;
        (1.0 - k * k * (3.0 - 2.0 * k), 2)
    }
}

/// Is the reading pet moving right now (so it needs every frame)?
pub(crate) fn read_moving(t: f32) -> bool {
    let c = t % READ_CYCLE;
    t < 0.9 || (11.9..12.4).contains(&c) || (13.7..14.2).contains(&c) || (16.9..17.7).contains(&c)
}

/// One blink somewhere in every 4.2 seconds, at a different moment each time, and now and then
/// a quick second one: a steady rhythm is what makes a face look mechanical.
fn blinking(t: f32) -> bool {
    const EVERY: f32 = 4.2;
    let n = (t / EVERY).floor();
    let at = 0.3 + chance(n) * (EVERY - 0.9);
    let k = t - n * EVERY - at;
    (0.0..0.12).contains(&k) || (chance(n + 977.0) > 0.7 && (0.24..0.34).contains(&k))
}

/// Standing still, the weight moves from one foot to the other now and then: (-1..1 which side,
/// 0..1 how far). Mostly it rests in the middle.
fn weight_shift(t: f32) -> f32 {
    const EVERY: f32 = 6.5;
    let n = (t / EVERY).floor();
    let k = (t - n * EVERY) / EVERY;
    let side = if chance(n + 31.0) > 0.5 { 1.0 } else { -1.0 };
    // lean over in the first part, hold, come back
    let lean = smooth(k / 0.15) - smooth((k - 0.55) / 0.15);
    side * lean
}

/// The body of `pet` at second `t` of `clip`.
/// How a pet gets along on the ground, if not like most: only some of the built-in pets.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Gait {
    Plain,
    Waddle, // the penguin
    Hop,    // the bunny and the frog
    Bounce, // Mochi, a soft round body
}

pub(crate) fn gait(pet: &Pet) -> Gait {
    if pet.build != Build::Legs {
        return Gait::Plain;
    }
    match pet.name {
        "Penguin" => Gait::Waddle,
        "Bunny" | "Frog" => Gait::Hop,
        "Mochi" => Gait::Bounce,
        _ => Gait::Plain,
    }
}

pub(crate) fn sample(pet: &Pet, clip: Clip, t: f32, p: &Push) -> Rig {
    let mut r = Rig::REST;
    let len = clip.secs().unwrap_or(1.0);
    let k = (t / len).clamp(0.0, 1.0);
    r.hem = t;
    r.tail = osc(t, 0.5) * 0.5;
    if blinking(t) {
        r.eyes = Eyes::Closed;
    }
    // breathing
    r.sy = 1.0 + 0.018 * osc(t, 0.4);
    if pet.build == Build::Hover {
        r.dy = 0.7 * osc(t, 0.45);
    }
    if pet.build == Build::Wheels {
        r.sy = 1.0 + 0.01 * osc(t, 1.3); // a running engine
    }
    match clip {
        Clip::Stand => {
            if pet.build != Build::Wheels {
                // shifts its weight now and then, with the head following a little later
                let w = weight_shift(t);
                let late = weight_shift(t - 0.25);
                r.dx = 0.45 * w;
                r.rot = -1.6 * w;
                r.head = (0.35 * late, 0.0);
                r.tail = 0.5 * osc(t, 0.5) - 0.4 * w;
            }
        }
        Clip::Sleep => {
            r.eyes = Eyes::Closed;
            r.crouch = 1.0;
            r.sy = 1.0;
            r.squash(0.95 + 0.04 * osc(t, 0.28));
            r.head = (0.0, 0.6 + 0.4 * osc(t, 0.28));
            r.arms = [4.0; 2];
            r.tail = 0.1 * osc(t, 0.2);
            if pet.build == Build::Hover {
                r.dy = -2.0 + 0.4 * osc(t, 0.2);
            }
        }
        Clip::Cheer => {
            r.eyes = Eyes::Happy;
            r.dy += 3.0 * osc(t, 1.4).abs();
            r.arms = [155.0 + 15.0 * osc(t, 2.8), 155.0 - 15.0 * osc(t, 2.8)];
            r.legs = [(-0.5, 0.0), (0.5, 0.0)];
            r.mouth = 0.7;
            r.tail = osc(t, 2.5);
        }
        Clip::Love => {
            r.eyes = Eyes::Happy;
            r.rot = 5.0 * osc(t, 0.9);
            r.squash(0.97 + 0.02 * osc(t, 1.8));
            r.tail = osc(t, 2.0);
            r.arms = [25.0, 25.0];
        }
        Clip::Stretch => {
            r.eyes = Eyes::Closed;
            r.squash(1.08 + 0.03 * osc(t, 0.7));
            r.arms = [165.0, 165.0];
            r.mouth = 0.6;
        }
        Clip::Tired => {
            r.eyes = Eyes::Half;
            r.squash(0.95);
            r.head = (0.0, 0.6 + 0.4 * osc(t, 0.3));
            r.shear = 0.04 * osc(t, 0.2);
        }
        Clip::Sad => {
            r.eyes = Eyes::Half;
            r.squash(0.96);
            r.head = (0.0, 0.8);
            r.look = -0.6;
            r.tail = 0.0;
        }
        Clip::Walk | Clip::Run => {
            let run = clip == Clip::Run;
            let hz = if run { 3.4 } else { 1.9 };
            let (s, c) = ((t * hz * TAU).sin(), (t * hz * TAU).cos());
            let step = if run { 2.2 } else { 1.5 };
            r.legs = [(s * step, (c * 1.2).max(0.0)), (-s * step, (-c * 1.2).max(0.0))];
            r.dy = if pet.build == Build::Legs { s.abs() * if run { 1.3 } else { 0.6 } } else { r.dy };
            if pet.build == Build::Legs {
                // squashes as a foot comes down, stretches on the way up
                let push = if run { 0.06 } else { 0.035 };
                r.squash(1.0 + push * (s.abs() - 0.55));
                r.head = (0.0, 0.3 * (1.0 - s.abs())); // the head dips a moment after each step
            }
            r.shear = if run { 0.16 } else { 0.05 };
            r.rot = if pet.build == Build::Legs { c * if run { 3.0 } else { 2.5 } } else { 0.0 };
            let sw = if run { 60.0 } else { 32.0 };
            r.arms = [10.0 - s * sw, 10.0 + s * sw];
            r.look = 0.8;
            r.turn = (t / 0.16).min(1.0);
            r.tail = osc(t, hz);
            r.wheel = t * if run { 1400.0 } else { 620.0 };
            if pet.build == Build::Wheels {
                r.dy = 0.18 * osc(t, 7.0).abs();
                r.shear = 0.0;
                r.rot = p.tilt + if run { -3.0 } else { 0.0 };
            }
            if pet.build == Build::Hover {
                r.rot = if run { 14.0 } else { 7.0 };
                r.shear = 0.0;
                r.dy += 0.6 * osc(t, 1.6); // drifting, not stepping
                if pet.machine() {
                    r.fx = Fx::Jets(0.6 + 0.4 * osc(t, 11.0)); // thrusters on as it goes
                }
            }
            // some of the pets go their own way
            match gait(pet) {
                Gait::Waddle => {
                    // short steps, rocking from foot to foot
                    r.legs = [(s * step * 0.5, (c * 0.8).max(0.0)), (-s * step * 0.5, (-c * 0.8).max(0.0))];
                    r.rot = s * if run { 11.0 } else { 9.0 };
                    r.shear = 0.0;
                    r.dy = 0.25 * s.abs();
                    r.arms = [30.0 + 18.0 * s, 30.0 - 18.0 * s]; // flippers out for balance
                }
                Gait::Hop => {
                    // both feet together, a hop at a time
                    let f = (t * if run { 2.6 } else { 1.7 }).fract();
                    let up = if f < 0.65 { (f / 0.65 * std::f32::consts::PI).sin() } else { 0.0 };
                    r.dy = up * if run { 3.6 } else { 2.6 };
                    r.legs = [(-0.6 * up, 0.9 * up), (0.6 * up, 0.9 * up)];
                    r.sy = 1.0;
                    r.squash(if f < 0.65 { 1.0 + 0.1 * up } else { 0.86 + 0.14 * ((f - 0.65) / 0.35) });
                    r.rot = -6.0 * up;
                    r.arms = [25.0 + 40.0 * up; 2];
                    r.head = (0.0, 0.0);
                }
                Gait::Bounce => {
                    // a soft round body: squishes down and springs up as it goes
                    let f = (t * if run { 3.0 } else { 2.0 }).fract();
                    let up = (f * std::f32::consts::PI).sin();
                    r.dy = up * 1.8;
                    r.sy = 1.0;
                    r.squash(0.88 + 0.2 * up);
                    r.rot = 4.0 * (f * std::f32::consts::TAU).sin();
                    r.shear = 0.0;
                }
                Gait::Plain => {}
            }
        }
        Clip::Pull => {
            let (px, py) = p.pull;
            r.eyes = Eyes::Wide;
            r.sy = 1.0;
            r.squash((1.0 + py).clamp(0.55, 1.6));
            r.shear = px.clamp(-0.8, 0.8);
            r.mouth = (px.abs() + py.abs()).min(0.8);
            r.arms = [60.0 + 90.0 * py.max(0.0), 60.0 + 90.0 * py.max(0.0)];
            r.look = px.signum() * 0.8;
        }
        Clip::Held => {
            r.eyes = Eyes::Wide;
            r.pivot = 1.0;
            r.rot = p.swing;
            r.squash(1.07);
            let kick = osc(t, 2.2);
            r.legs = [(-1.0 + kick, 0.6 + 0.6 * kick), (1.0 + kick, 0.6 - 0.6 * kick)];
            r.arms = [125.0 + 25.0 * osc(t, 2.6), 125.0 - 25.0 * osc(t, 2.6)];
            r.mouth = 0.4;
            r.tail = osc(t, 1.6);
            r.wheel = t * 200.0;
        }
        Clip::Fall => {
            r.eyes = Eyes::Wide;
            r.pivot = 0.5;
            r.rot = p.spin;
            r.squash(1.06);
            r.arms = [150.0 + 20.0 * osc(t, 5.0), 150.0 - 20.0 * osc(t, 5.0)];
            r.legs = [(-1.2, 0.5 + 0.5 * osc(t, 4.0)), (1.2, 0.5 - 0.5 * osc(t, 4.0))];
            r.mouth = 1.0;
            r.wheel = t * 900.0;
        }
        Clip::Land => {
            r.squash(1.0 - 0.38 * (1.0 - k) * (k * TAU * 1.2).cos().abs());
            r.eyes = Eyes::Closed;
            r.arms = [70.0 * (1.0 - k); 2];
            r.crouch = 0.8 * (1.0 - k);
        }
        Clip::Boing => {
            let w = (1.0 - k) * (1.0 - k);
            r.sy = 1.0;
            r.squash(1.0 - 0.3 * w * (t * 22.0).cos());
            r.shear = 0.45 * w * p.hit * (t * 24.0).cos();
            r.eyes = if k < 0.6 { Eyes::Wide } else { Eyes::Open };
            r.tail = osc(t, 4.0);
        }
        Clip::Flinch => {
            let w = 1.0 - k;
            r.eyes = Eyes::Closed;
            r.dx = p.hit * 2.2 * w * w * (1.0 + 0.4 * (t * 60.0).sin());
            r.rot = p.hit * 26.0 * w * w;
            r.sy = 1.0;
            r.squash(1.0 - 0.18 * w);
            r.arms = [80.0 * w; 2];
            r.mouth = w;
            r.red = 0.55 * (1.0 - (t / 0.18)).max(0.0);
        }
        Clip::Dizzy => {
            r.eyes = Eyes::Dizzy;
            r.rot = 9.0 * osc(t, 0.8) * (1.0 - 0.5 * k);
            r.dx = 0.8 * osc(t, 0.8);
            r.head = (0.7 * osc(t, 0.8 + 0.1), 0.3);
            r.arms = [35.0 + 20.0 * osc(t, 1.1), 35.0 - 20.0 * osc(t, 1.1)];
            r.mouth = 0.5;
        }
        Clip::Angry => {
            r.eyes = Eyes::Angry;
            r.red = 0.45 * ease(t, len, 0.25);
            r.dx = 0.35 * osc(t, 11.0);
            r.dy += 0.8 * osc(t, 3.0).abs();
            r.arms = [60.0, 60.0];
            r.squash(1.04);
            r.mouth = 0.4;
        }
        Clip::Eat => {
            let gone = (k * 1.12 - 0.08).clamp(0.0, 1.0);
            r.prop = Prop::Food(p.food, (gone * 4.0).floor() / 4.0);
            r.arms_front = true;
            r.arms = [95.0, 95.0];
            let chew = osc(t, 3.0);
            r.mouth = if chew > 0.0 { 0.9 } else { 0.1 };
            r.eyes = if k > 0.25 { Eyes::Happy } else { Eyes::Open };
            r.head = (0.0, 0.3 * chew.max(0.0));
            r.sy = 1.0;
            r.squash(1.0 + 0.03 * chew);
            r.tail = osc(t, 2.0);
            if pet.machine() {
                r.dx = 0.15 * osc(t, 9.0); // gulping it down
            }
        }
        Clip::Look => {
            r.look = if k < 0.4 { -1.0 } else if k < 0.8 { 1.0 } else { 0.0 };
            r.head = (r.look * 0.6, 0.0);
            r.shear = r.look * 0.03;
        }
        Clip::Wave => {
            let e = ease(t, len, 0.25);
            r.arms[1] = 10.0 + (140.0 + 22.0 * osc(t, 2.6)) * e;
            r.eyes = Eyes::Happy;
            r.rot = -3.0 * e;
            r.mouth = 0.6 * e;
        }
        Clip::Dance => {
            let beat = osc(t, 1.1);
            r.dx = 1.4 * beat;
            r.rot = 7.0 * beat;
            r.dy += 1.0 * osc(t, 2.2).abs();
            r.arms = [90.0 + 60.0 * beat, 90.0 - 60.0 * beat];
            r.legs = [(0.0, (1.2 * beat).max(0.0)), (0.0, (-1.2 * beat).max(0.0))];
            r.eyes = Eyes::Happy;
            r.tail = osc(t, 2.2);
            r.wheel = 60.0 * beat;
            r.look = beat;
        }
        Clip::Hop => {
            let h = arc(t, 0.2, 0.45) + 0.7 * arc(t, 0.75, 0.4);
            r.dy += 5.0 * h;
            r.squash(if h > 0.05 { 1.06 } else if (0.1..1.25).contains(&t) { 0.88 } else { 1.0 });
            r.arms = [20.0 + 90.0 * h; 2];
            r.legs = [(-0.6 * h, 0.4 * h), (0.6 * h, 0.4 * h)];
        }
        Clip::Yawn => {
            let e = ease(t, len, 0.5);
            r.eyes = if e > 0.4 { Eyes::Closed } else { Eyes::Half };
            r.mouth = e;
            r.squash(1.0 + 0.05 * e);
            r.arms = [10.0 + 130.0 * e, 10.0 + 60.0 * e];
            r.head = (0.0, -0.4 * e);
        }
        Clip::Sneeze => {
            if k < 0.5 {
                r.eyes = Eyes::Half;
                r.head = (-0.3, -1.0 * k * 2.0);
                r.mouth = k;
                r.rot = -7.0 * k * 2.0;
            } else {
                let w = (1.0 - k) * 2.0;
                r.eyes = Eyes::Closed;
                r.rot = 14.0 * w * w;
                r.dx = 0.4 * osc(t, 12.0) * w;
                r.squash(1.0 - 0.14 * w);
                r.dy += 1.0 * arc(t, 0.8, 0.2);
            }
        }
        Clip::Sit => {
            let e = ease(t, len, 0.3);
            r.crouch = e;
            r.legs = [(-1.6 * e, 0.0), (1.6 * e, 0.0)];
            r.look = 0.8 * osc(t, 0.2);
            r.head = (0.0, 0.3 * osc(t, 0.6) * e);
        }
        Clip::Spin => {
            // turns on the spot like a card seen from the side
            let a = (k * TAU * 3.0).cos();
            r.sx = if a.abs() < 0.12 { 0.12 * a.signum() } else { a };
            r.dy += 0.6 * osc(t, 3.0).abs();
            r.arms = [70.0; 2];
            r.tail = 1.0;
        }
        Clip::Hungry => {
            r.eyes = if osc(t, 0.5) > -0.5 { Eyes::Half } else { Eyes::Closed };
            r.arms_front = true;
            r.arms = [35.0 + 12.0 * osc(t, 1.6), 35.0 - 12.0 * osc(t, 1.6)];
            r.squash(0.96);
            r.look = 0.6;
            if pet.machine() {
                r.dx = if (t * 3.0).fract() < 0.3 { 0.3 * osc(t, 14.0) } else { 0.0 }; // sputter
            }
        }
        Clip::Groom => {
            r.arms_front = true;
            r.arms = [10.0, 120.0 + 18.0 * osc(t, 2.4)];
            r.eyes = Eyes::Closed;
            r.head = (0.3 * osc(t, 2.4), 0.2);
            r.rot = 3.0;
        }
        Clip::Wag => {
            r.tail = osc(t, 4.5);
            r.rot = 4.0 * osc(t, 4.5);
            r.eyes = Eyes::Happy;
            r.mouth = 0.5 + 0.3 * osc(t, 5.0);
            r.dy += 0.8 * osc(t, 2.2).abs();
        }
        Clip::Pounce => {
            if t < 0.6 {
                r.squash(0.82);
                r.crouch = 0.8;
                r.dx = 0.4 * osc(t, 5.0); // wiggle
                r.eyes = Eyes::Wide;
                r.look = 1.0;
                r.tail = osc(t, 3.0);
            } else {
                r.dy += 4.0 * arc(t, 0.6, 0.35);
                r.rot = 10.0 * ease(t, len, 0.3);
                r.arms = [100.0 * (1.0 - k), 100.0 * (1.0 - k)];
            }
        }
        Clip::Jiggle => {
            let w = 1.0 - k;
            r.sy = 1.0;
            r.squash(1.0 + 0.32 * w * osc(t, 3.2));
            r.shear = 0.12 * w * osc(t, 1.6);
            r.eyes = Eyes::Happy;
        }
        Clip::Phone | Clip::Sip => {
            let e = ease(t, len, 0.35);
            r.arms_front = true;
            let up = clip == Clip::Sip && (t * 0.8).fract() > 0.45;
            r.arms = [10.0, 10.0 + e * if up { 125.0 } else { 95.0 }];
            r.prop = if e < 0.6 { Prop::None } else if clip == Clip::Phone { Prop::Phone } else { Prop::Cup };
            r.head = if up { (0.0, -0.5) } else { (0.0, 0.4 * e) };
            r.eyes = if up { Eyes::Closed } else { Eyes::Half };
            r.look = 0.8;
        }
        Clip::Backflip => {
            let h = arc(t, 0.25, 0.75);
            r.squash(if t < 0.25 { 0.8 } else if t > 1.0 { 0.9 } else { 1.0 });
            r.dy += 9.0 * h;
            r.pivot = 0.5;
            r.rot = -360.0 * ((t - 0.25) / 0.75).clamp(0.0, 1.0);
            r.arms = [40.0 + 110.0 * h; 2];
            r.crouch = 0.7 * h;
        }
        Clip::Rev => {
            r.dx = 0.22 * osc(t, 16.0);
            r.dy = 0.25 * osc(t, 11.0).abs();
            r.rot = -2.5 * ease(t, len, 0.3);
            r.wheel = t * 2200.0;
            r.eyes = Eyes::Angry;
        }
        Clip::Drift => {
            r.wheel = t * 2000.0;
            r.rot = -6.0 + 3.0 * osc(t, 2.5);
            r.shear = 0.14;
            r.dx = 0.3 * osc(t, 8.0);
            r.eyes = Eyes::Angry;
        }
        Clip::Honk => {
            let beat = (t * 2.5).fract();
            r.squash(1.0 - 0.14 * (1.0 - beat));
            r.eyes = Eyes::Wide;
        }
        Clip::Glitch => {
            r.glitch = if (t * 3.0).fract() < 0.6 { 1 + (t * 14.0) as u32 } else { 0 };
            r.eyes = if (t * 5.0).fract() < 0.4 { Eyes::Dizzy } else { Eyes::Wide };
            r.dx = if r.glitch > 0 { 0.5 * osc(t, 9.0) } else { 0.0 };
            r.arms = [10.0 + 100.0 * (t * 4.0).fract(), 10.0];
        }
        Clip::Slide => {
            let e = ease(t, len, 0.35);
            r.rot = 78.0 * e;
            r.pivot = 0.35;
            r.turn = e;
            r.dy += -3.2 * e;
            r.arms = [10.0 + 60.0 * e; 2];
            r.eyes = Eyes::Happy;
        }
        Clip::Roar => {
            let e = ease(t, len, 0.4);
            r.mouth = 1.3 * e;
            r.rot = -8.0 * e;
            r.squash(1.0 + 0.06 * e);
            r.dx = 0.35 * osc(t, 13.0) * e;
            r.arms = [10.0 + 70.0 * e; 2];
            r.eyes = Eyes::Angry;
            r.tail = osc(t, 2.0);
        }
        Clip::Spook => {
            let e = ease(t, len, 0.5);
            r.alpha = 1.0 - 0.75 * e * (0.5 + 0.5 * osc(t, 0.8).abs());
            r.squash(1.0 + 0.16 * e);
            r.arms = [10.0 + 130.0 * e; 2];
            r.mouth = e;
            r.eyes = Eyes::Wide;
            r.dy += 2.0 * e;
        }
        Clip::Loop => {
            let a = k * TAU;
            r.dx = 4.0 * a.sin();
            r.dy += 4.0 * (1.0 - a.cos());
            r.rot = -360.0 * k;
            r.pivot = 0.5;
            r.eyes = Eyes::Happy;
            r.arms = [90.0; 2];
        }
        Clip::Vanish => {
            r.alpha = if (0.35..1.25).contains(&t) { 0.0 } else { 1.0 };
            if t < 0.35 {
                r.squash(1.0 - 0.5 * t);
                r.arms_front = true;
                r.arms = [95.0, 95.0];
                r.eyes = Eyes::Closed;
            }
        }
        Clip::Float => {
            let e = ease(t, len, 0.9);
            r.dy += 7.0 * e + 0.6 * osc(t, 0.6);
            r.rot = 14.0 * osc(t, 0.35) * e;
            r.pivot = 0.5;
            r.arms = [10.0 + 75.0 * e, 10.0 + 65.0 * e];
            r.legs = [(-1.0 * e, 0.4 * e), (1.0 * e, 0.0)];
            r.eyes = Eyes::Happy;
        }
        Clip::Hops => {
            let f = (t * 2.0).fract();
            let h = if f < 0.7 { 4.0 * (f / 0.7) * (1.0 - f / 0.7) } else { 0.0 };
            r.dy += 4.0 * h;
            r.squash(if f < 0.7 { 1.0 + 0.08 * h } else { 0.82 });
            r.arms = [20.0 + 50.0 * h; 2];
            r.look = 0.8;
            r.turn = 1.0f32.min(t / 0.16).min((len - t) / 0.16).max(0.0);
        }
        Clip::Tongue => {
            let out = arc(t, 0.5, 0.5);
            r.look = 1.0;
            r.prop = Prop::Tongue(out);
            r.mouth = if out > 0.02 { 0.8 } else { 0.0 };
            r.squash(1.0 - 0.06 * out);
            r.eyes = if t > 1.05 { Eyes::Happy } else { Eyes::Wide };
        }
        Clip::Beam => {
            r.dy += 1.5;
            r.prop = Prop::Beam(ease(t, len, 0.4));
            r.eyes = Eyes::Happy;
        }
        Clip::Groove => {
            // knees and hips, with a bounce on the beat
            let sway = osc(t, 1.0);
            r.squash(1.0 - 0.13 * p.beat);
            r.dy += 1.1 * (1.0 - p.beat) * osc(t, 2.0).abs();
            r.rot = 6.0 * sway;
            r.dx = 1.0 * sway;
            r.arms = [70.0 + 55.0 * sway, 70.0 - 55.0 * sway];
            r.legs = [(-0.4, (0.9 * sway).max(0.0)), (0.4, (-0.9 * sway).max(0.0))];
            r.head = (0.6 * sway, 0.4 * p.beat);
            r.eyes = if k < 0.5 { Eyes::Happy } else { Eyes::Open };
            r.look = sway;
            r.tail = osc(t, 2.0);
            if pet.build == Build::Wheels {
                r.rot = 5.0 * sway; // a lowrider
                r.dy = 1.6 * p.beat;
                r.squash(1.0 + 0.06 * p.beat);
            }
        }
        Clip::Headbang => {
            r.head = (0.0, -0.8 + 2.0 * p.beat.max(0.5 + 0.5 * osc(t, 2.0)));
            r.rot = 5.0 * osc(t, 2.0);
            r.shear = 0.05 * osc(t, 2.0);
            r.eyes = Eyes::Closed;
            r.arms = [125.0 + 14.0 * osc(t, 2.0), 125.0 - 14.0 * osc(t, 2.0)];
            r.legs = [(-0.8, 0.0), (0.8, 0.0)];
            r.mouth = 0.5;
            r.tail = osc(t, 2.0);
        }
        Clip::Disco => {
            // point up, point down, swap
            let left = (t * 1.0).fract() < 0.5;
            let up = 150.0 + 10.0 * p.beat;
            r.arms = if left { [up, 25.0] } else { [25.0, up] };
            r.rot = if left { -7.0 } else { 7.0 };
            r.dx = if left { -0.8 } else { 0.8 };
            r.dy += 0.9 * p.beat;
            r.look = if left { -1.0 } else { 1.0 };
            r.legs = if left { [(-0.9, 0.0), (0.0, 0.6 * p.beat)] } else { [(0.0, 0.6 * p.beat), (0.9, 0.0)] };
            r.eyes = Eyes::Happy;
            r.mouth = 0.5;
            r.tail = osc(t, 1.0);
        }
        Clip::Type => {
            // sitting down with a laptop, hands flying
            let e = ease(t, len, 0.3);
            r.crouch = e;
            r.legs = [(-1.2 * e, 0.0), (1.2 * e, 0.0)];
            r.prop = if e > 0.5 { Prop::Laptop(0.5 + 0.5 * osc(t, 3.1) * osc(t, 1.3)) } else { Prop::None };
            r.arms_front = true;
            r.arms = [34.0 + 9.0 * osc(t, 6.0), 34.0 - 9.0 * osc(t, 6.0)];
            r.eyes = if blinking(t) { Eyes::Closed } else { Eyes::Open };
            r.look = 0.7 * osc(t, 0.45);
            r.head = (0.0, 0.3 + 0.2 * osc(t, 1.5));
            if pet.arms.is_none() {
                r.crouch = 0.0;
                r.prop = Prop::None;
                r.dy += 0.25 * osc(t, 5.0).abs(); // hums along
            }
        }
        Clip::Read => {
            // sits down with a book; looks up at you now and then, turns a page now and then
            let (up, page, sit) = reading(t);
            r.crouch = sit;
            r.legs = [(-1.2 * sit, 0.0), (1.2 * sit, 0.0)];
            r.arms_front = true;
            r.arms = [40.0, 40.0 + 6.0 * page];
            r.prop = if sit > 0.5 { Prop::Book(page) } else { Prop::None };
            r.head = (0.0, 0.5 - 0.6 * up);
            r.eyes = if up > 0.5 { Eyes::Open } else { Eyes::Half };
            r.look = 0.6 * (1.0 - up); // down at the book, then straight at you
            if pet.arms.is_none() {
                // no hands for a book: it just sits quietly and keeps an eye on you
                r.crouch = 0.0;
                r.prop = Prop::None;
            }
        }
        Clip::Meditate => {
            // sits with its eyes shut, hands out, and swells and settles with the breath
            let sit = (t / 0.8).min(1.0);
            let (full, _) = breath(t);
            r.crouch = sit;
            r.legs = [(-1.2 * sit, 0.0), (1.2 * sit, 0.0)];
            r.arms = [55.0 + 10.0 * full, 55.0 + 10.0 * full];
            r.eyes = Eyes::Closed;
            r.squash(1.0 + 0.07 * full);
            r.head = (0.0, -0.3 * full);
            r.dy += 0.4 * full;
            if pet.arms.is_none() {
                r.crouch = 0.0;
            }
        }
        Clip::Think => {
            let e = ease(t, len, 0.4);
            r.arms_front = true;
            r.arms = [10.0, 10.0 + 95.0 * e];
            r.look = 0.9 * e;
            r.head = (0.0, -0.4 * e);
            r.rot = -2.5 * e;
            r.eyes = if osc(t, 0.3) > 0.7 { Eyes::Closed } else { Eyes::Open };
        }
        Clip::Hot => {
            // wiping its brow, panting
            r.eyes = if osc(t, 0.5) > 0.2 { Eyes::Closed } else { Eyes::Half };
            r.arms = [12.0, 12.0];
            r.arms_front = true;
            r.arms[1] = 118.0 + 16.0 * osc(t, 1.2);
            r.mouth = 0.45 + 0.35 * osc(t, 2.4);
            r.squash(0.97 + 0.02 * osc(t, 2.4));
            r.red = 0.18 * ease(t, len, 0.6);
            if pet.arms.is_none() {
                r.dx = 0.12 * osc(t, 12.0);
            }
        }
        Clip::Low => {
            let e = ease(t, len, 0.7);
            r.eyes = if osc(t, 0.4) > 0.0 { Eyes::Half } else { Eyes::Closed };
            r.squash(1.0 - 0.1 * e);
            r.head = (0.0, 1.0 * e);
            r.shear = 0.07 * e * osc(t, 0.3);
            r.arms = [4.0; 2];
        }
        Clip::Charge => {
            let e = ease(t, len, 0.25);
            r.eyes = Eyes::Wide;
            r.dx = 0.4 * e * osc(t, 14.0);
            r.squash(1.0 + 0.08 * e);
            r.arms = [10.0 + 80.0 * e, 10.0 + 80.0 * e];
            r.dy += 1.2 * e * osc(t, 3.0).abs();
            r.mouth = 0.6 * e;
        }
        Clip::Climb => {
            let s = osc(t, 1.5);
            r.arms = [140.0 + 28.0 * s, 140.0 - 28.0 * s];
            r.legs = [(-0.2, 0.5 + 0.5 * s), (0.2, 0.5 - 0.5 * s)];
            r.rot = 2.5 * s;
            r.look = 0.0;
        }
        Clip::Hovering => {
            // level, leaning a little into where it goes, bobbing on its thrusters; a moment of
            // surprise when it is let go, then calm
            let e = (t / 0.3).min(1.0);
            r.pivot = 0.5;
            r.rot = p.tilt * e;
            r.dy += 1.1 * osc(t, 1.3) + 0.6 * osc(t, 0.37);
            r.sy = 1.0 + 0.03 * osc(t, 2.6);
            r.arms = [55.0 + 12.0 * osc(t, 1.1), 55.0 - 12.0 * osc(t, 1.1)];
            r.legs = [(-0.4, 0.3 + 0.2 * osc(t, 1.4)), (0.4, 0.3 - 0.2 * osc(t, 1.4))];
            r.eyes = if t < 0.45 { Eyes::Wide } else { Eyes::Open };
            r.look = (p.tilt / 18.0).clamp(-1.0, 1.0);
            r.tail = osc(t, 1.2);
            if pet.machine() {
                r.fx = Fx::Jets(0.7 + 0.3 * osc(t, 9.0)); // its thrusters
            }
        }
        Clip::Floating => {
            // weightless: arms and legs out like a spacewalk, turning slowly head over heels
            r.pivot = 0.5;
            r.rot = p.spin;
            r.dy += 0.6 * osc(t, 0.5);
            r.arms = [70.0 + 25.0 * osc(t, 0.45), 115.0 - 25.0 * osc(t, 0.45)];
            r.legs = [(-1.1 + 0.4 * osc(t, 0.38), 0.5), (1.1 - 0.4 * osc(t, 0.38), 0.2 + 0.2 * osc(t, 0.5))];
            r.eyes = if t < 0.4 { Eyes::Wide } else { Eyes::Happy };
            r.mouth = 0.25;
            r.look = osc(t, 0.2) * 0.6;
            r.tail = osc(t, 0.6);
        }
        Clip::Glide => {
            r.rot = 7.0 * osc(t, 0.35);
            r.pivot = 1.0;
            r.arms = [35.0 + 10.0 * osc(t, 0.8), 172.0];
            r.legs = [(-0.8 + 0.3 * osc(t, 0.9), 0.3), (0.6, 0.2)];
            r.prop = Prop::Umbrella;
            r.eyes = Eyes::Happy;
        }
        Clip::Wheelie => {
            let e = ease(t, len, 0.4);
            r.rot = -24.0 * e;
            r.dx = -1.0 * e;
            r.dy = 2.2 * e;
            r.wheel = t * 1200.0;
            r.eyes = Eyes::Happy;
        }
        Clip::Swinging => {
            r.pivot = 1.0;
            r.rot = p.swing;
            r.arms = [70.0 + 20.0 * osc(t, 0.8), 174.0];
            r.reach = 1.45;
            r.legs = [(-1.3 + 0.4 * osc(t, 0.9), 0.6), (1.0 + 0.4 * osc(t, 0.9), 0.2)];
            r.look = 0.8;
            r.wing = 0.6;
        }
        Clip::Zipping => {
            r.arms = [172.0, 172.0];
            r.reach = 1.35;
            r.squash(1.1);
            r.legs = [(-0.3, 0.0), (0.3, 0.3)];
            r.head = (0.0, -0.4);
        }
        Clip::Hanging => {
            let e = (t / 0.35).min(1.0);
            r.pivot = 0.5;
            r.rot = 180.0 * e + p.swing;
            r.arms = [16.0 + 8.0 * osc(t, 0.4), 16.0 - 8.0 * osc(t, 0.4)];
            r.legs = [(0.8 * e, 0.0), (-0.8 * e, 0.0)];
            r.look = osc(t, 0.23);
        }
        Clip::Flying => {
            let e = (t / 0.25).min(1.0);
            r.pivot = 0.5;
            r.rot = p.tilt * e;
            r.dy += 0.5 * osc(t, 0.9);
            let flat = (p.tilt / 50.0).clamp(0.0, 1.0);
            r.arms = [14.0 + 30.0 * (1.0 - flat) * e, 20.0 + (30.0 + 100.0 * flat) * e];
            r.legs = [(-0.3 - 0.4 * flat, 0.2), (0.3 - 0.4 * flat, 0.0)];
            r.wing = e;
            r.look = 0.6;
            r.turn = flat * 0.6;
            r.fx = powers::flight(pet, e, t);
        }
        Clip::Vault => {
            let e = (t / 0.15).min(1.0);
            r.arms = [150.0 * e + 10.0, 165.0 * e + 8.0];
            r.legs = [(-1.0 * e, 1.0 * e), (1.0 * e, 0.3)];
            r.crouch = 0.35 * e;
            r.rot = 10.0 * e;
            r.pivot = 0.5;
            r.squash(1.0 + 0.07 * e);
            r.eyes = Eyes::Angry;
            r.wing = e;
        }
        Clip::Brace => {
            let e = (t / 0.3).min(1.0);
            r.arms = [120.0 * e, 60.0 * e + 10.0];
            r.legs = [(-1.1 * e, 0.8 * e), (1.0 * e, 0.0)];
            r.rot = 6.0 * e;
            r.pivot = 0.5;
            r.eyes = Eyes::Angry;
            r.wing = e;
        }
        Clip::Dangling => {
            r.pivot = 1.0;
            r.rot = p.swing;
            r.arms = [30.0 + 12.0 * osc(t, 0.7), 174.0];
            r.reach = 1.2;
            r.legs = [(-0.5 + 0.3 * osc(t, 0.8), 0.3), (0.5 + 0.3 * osc(t, 0.8), 0.0)];
            r.look = osc(t, 0.3);
            r.wing = 0.4;
        }
        Clip::Warping => {
            // gone in the middle of it
            let away = 1.0 - ((t - rescue::WARP).abs() / rescue::WARP).min(1.0);
            let portal = pet.gear.door;
            r.alpha = (1.0 - away * 1.25).max(0.0);
            r.squash(1.0 - 0.22 * away);
            r.arms = [10.0 + 60.0 * away, 10.0 + 95.0 * away];
            r.eyes = Eyes::Angry;
            r.fx = if portal { Fx::Portal((away * 1.6).min(1.0)) } else { Fx::None };
        }
        Clip::SuperLand => {
            // down on one knee, a fist on the ground
            let e = if t < 0.65 { 1.0 } else { 1.0 - ((t - 0.65) / 0.35).min(1.0) };
            let boom = (t / 0.5).min(1.0);
            r.crouch = 0.75 * e;
            r.squash(1.0 - 0.20 * e * (1.0 - 0.5 * boom));
            r.arms = [125.0 * e, 12.0];
            r.legs = [(-1.5 * e, 0.0), (1.4 * e, 0.0)];
            r.head = (0.0, 0.5 * e);
            r.dx = if t < 0.25 { 0.4 * osc(t, 13.0) } else { 0.0 };
            r.eyes = if t < 0.6 { Eyes::Closed } else { Eyes::Open };
            r.wing = 0.6 * e;
            r.fx = if t < 0.5 { Fx::Ring(boom) } else { Fx::None };
        }
        _ => powers::pose(&mut r, clip, t),
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) const ALL: &[Clip] = &[
        Clip::Stand, Clip::Sleep, Clip::Cheer, Clip::Love, Clip::Stretch, Clip::Tired, Clip::Sad, Clip::Walk, Clip::Run, Clip::Pull, Clip::Held,
        Clip::Fall, Clip::Land, Clip::Boing, Clip::Flinch, Clip::Dizzy, Clip::Angry, Clip::Eat, Clip::Look, Clip::Wave, Clip::Dance, Clip::Hop,
        Clip::Yawn, Clip::Sneeze, Clip::Sit, Clip::Spin, Clip::Hungry, Clip::Groom, Clip::Wag, Clip::Pounce, Clip::Jiggle, Clip::Phone, Clip::Sip,
        Clip::Backflip, Clip::Rev, Clip::Drift, Clip::Honk, Clip::Glitch, Clip::Slide, Clip::Roar, Clip::Spook, Clip::Loop, Clip::Vanish,
        Clip::Float, Clip::Hops, Clip::Tongue, Clip::Beam, Clip::Wheelie, Clip::Groove, Clip::Headbang, Clip::Disco, Clip::Climb, Clip::Glide, Clip::Hot, Clip::Low, Clip::Charge, Clip::Type, Clip::Think, Clip::Read, Clip::Meditate,
        Clip::Blast, Clip::Soar, Clip::Flare, Clip::Punch, Clip::Storm, Clip::Stomp, Clip::Zap, Clip::Swing, Clip::Hang, Clip::Line, Clip::Portal, Clip::Levitate, Clip::Pulse, Clip::Fade, Clip::Shrink, Clip::Giant, Clip::Slice, Clip::Reach, Clip::Bloom, Clip::Lull, Clip::Doubles, Clip::Moonrise, Clip::BigFist, Clip::Kneel, Clip::Echo, Clip::Dash, Clip::Spikes,
        Clip::Bubble, Clip::Orbit, Clip::Blaze, Clip::Surf, Clip::Limbs, Clip::Lob, Clip::Flick, Clip::Swinging, Clip::Zipping, Clip::Hanging, Clip::Flying, Clip::Vault, Clip::Brace, Clip::Dangling, Clip::Warping, Clip::SuperLand,
    ];

    fn each(mut f: impl FnMut(&Pet, Clip, f32, Rig)) {
        for pet in PETS.iter() {
            for &c in ALL {
                let len = c.secs().unwrap_or(6.0);
                let mut t = 0.0;
                while t <= len {
                    f(pet, c, t, sample(pet, c, t, &Push::NONE));
                    t += 0.031;
                }
            }
        }
    }

    #[test]
    fn every_pose_of_every_act_is_sane() {
        each(|pet, c, t, r| {
            let what = format!("{} {c:?} at {t:.2}", pet.name);
            assert!(r.sy.is_finite() && r.sy > 0.4 && r.sy < 1.8, "{what}: height {}", r.sy);
            assert!(r.sx.is_finite() && r.sx.abs() > 0.05 && r.sx.abs() < 1.8, "{what}: width {}", r.sx);
            assert!((0.0..=1.0).contains(&r.alpha) && (0.0..=1.0).contains(&r.red), "{what}");
            assert!((0.0..=1.0).contains(&r.crouch), "{what}: crouch {}", r.crouch);
            assert!(r.dx.abs() <= 6.0 && (-4.0..=13.0).contains(&r.dy), "{what}: moved to {},{}", r.dx, r.dy);
            assert!(r.look.abs() <= 1.0 && r.tail.abs() <= 1.01 && (0.0..=1.0).contains(&r.turn), "{what}");
        });
    }

    #[test]
    fn acts_start_and_end_close_to_standing_so_nothing_snaps() {
        for pet in PETS.iter() {
            for &c in COMMON.iter().chain(COMMON_MACHINE).chain(pet.tricks) {
                let len = c.secs().expect("an act must end by itself");
                let stand = sample(pet, Clip::Stand, len, &Push::NONE);
                let end = sample(pet, c, len, &Push::NONE);
                let turn = end.rot.rem_euclid(360.0);
                assert!(turn < 8.0 || turn > 352.0, "{} {c:?} ends turned by {turn}", pet.name);
                assert!((end.dy - stand.dy).abs() < 2.5, "{} {c:?} ends at height {}", pet.name, end.dy);
                assert_eq!(end.alpha, 1.0, "{} {c:?} ends see-through", pet.name);
            }
        }
    }

    #[test]
    fn one_act_melts_into_the_next_and_ends_exactly_on_it() {
        let cat = &PETS[0];
        let from = sample(cat, Clip::Run, 0.37, &Push::NONE);
        let to = sample(cat, Clip::Stand, 0.0, &Push::NONE);
        assert_eq!(from.mix(&to, 1.0), to);
        let half = from.mix(&to, 0.5);
        assert!((half.arms[1] - (from.arms[1] + to.arms[1]) / 2.0).abs() < 1e-3);
        // a spin that ended at 350 degrees comes back the short way
        let spun = Rig { rot: 350.0, ..Rig::REST };
        let back = spun.mix(&Rig::REST, 0.5);
        assert!((back.rot.rem_euclid(360.0) - 355.0).abs() < 1e-3, "{}", back.rot);
    }

    #[test]
    fn blinks_come_at_uneven_moments_but_often_enough() {
        let starts: Vec<f32> = (1..4000)
            .map(|i| i as f32 * 0.01)
            .filter(|t| blinking(*t) && !blinking(*t - 0.01))
            .collect();
        assert!(starts.len() >= 8, "only {} blinks in 40 s", starts.len());
        let gaps: Vec<f32> = starts.windows(2).map(|w| w[1] - w[0]).collect();
        let (lo, hi) = gaps.iter().fold((f32::MAX, 0.0f32), |(a, b), g| (a.min(*g), b.max(*g)));
        assert!(hi - lo > 1.0, "blinks are too regular: {gaps:?}");
    }

    #[test]
    fn standing_still_shifts_its_weight_only_a_little() {
        for pet in PETS.iter() {
            for i in 0..300 {
                let r = sample(pet, Clip::Stand, i as f32 * 0.1, &Push::NONE);
                assert!(r.dx.abs() <= 0.5 && r.rot.abs() <= 2.0, "{} at {}", pet.name, i);
            }
        }
    }

    #[test]
    fn legs_alternate_while_walking() {
        let cat = &PETS[0];
        let mut lead = [false; 2];
        for i in 0..40 {
            let r = sample(cat, Clip::Walk, i as f32 * 0.025, &Push::NONE);
            assert!(r.legs[0].1 == 0.0 || r.legs[1].1 == 0.0, "both feet off the ground while walking");
            lead[(r.legs[0].0 > r.legs[1].0) as usize] = true;
        }
        assert!(lead[0] && lead[1]);
    }

    #[test]
    fn sleeping_pets_have_their_eyes_shut_and_lie_low() {
        for i in 0..200 {
            let r = sample(&PETS[0], Clip::Sleep, i as f32 * 0.05, &Push::NONE);
            assert!(r.eyes == Eyes::Closed && r.crouch == 1.0);
        }
    }
}
