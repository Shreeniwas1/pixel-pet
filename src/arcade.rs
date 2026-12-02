//! The games window. A menu of four short games (Catch, Runner,
//! Memory, Whack-a-Bug), open any time from the hub and offered in breaks on the focus card. Each
//! game gives a little experience, at most DAILY_XP a day from all of them together, so playing
//! helps the pet level up without taking the place of focus rounds and tasks.

use crate::prelude::*;

/// The window in layout units (times the screen's scale).
pub(crate) const W: i32 = 380;
pub(crate) const H: i32 = 300;
pub(crate) const TITLE: i32 = 30;
/// Where the pet's feet are in the games that have ground.
pub(crate) const GROUND: i32 = H - 34;
/// How big a cell of the pet is, in layout units.
pub(crate) const CELL: f32 = 2.2;
/// Experience a day from games, all of them together.
pub(crate) const DAILY_XP: u32 = 30;
/// High scores kept for each game.
pub(crate) const KEEP: usize = 5;

/// Put a score into a game's table (best first, at most KEEP). Its place from 0, if it got in.
pub(crate) fn record(list: &mut Vec<(u32, u32)>, score: i32, day: u32) -> Option<usize> {
    if score <= 0 {
        return None;
    }
    let score = score as u32;
    let at = list.iter().position(|(s, _)| score > *s).unwrap_or(list.len());
    if at >= KEEP {
        return None;
    }
    list.insert(at, (score, day));
    list.truncate(KEEP);
    Some(at)
}

/// The tables as kept in the settings file: "12@20000 8@20001|...", a game each.
pub(crate) fn scores_text(all: &[Vec<(u32, u32)>; 4]) -> String {
    all.iter().map(|l| l.iter().map(|(s, d)| format!("{s}@{d}")).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("|")
}

pub(crate) fn scores_from(text: &str) -> [Vec<(u32, u32)>; 4] {
    let mut all: [Vec<(u32, u32)>; 4] = Default::default();
    for (list, part) in all.iter_mut().zip(text.split('|')) {
        for e in part.split_whitespace() {
            let mut it = e.split('@');
            if let (Some(Ok(s)), Some(Ok(d))) = (it.next().map(str::parse), it.next().map(str::parse)) {
                if s > 0 && list.len() < KEEP {
                    list.push((s, d));
                }
            }
        }
        list.sort_by(|a, b| b.0.cmp(&a.0));
    }
    all
}

/// Hearts left, top left of the field.
pub(crate) unsafe fn hearts(dc: HDC, z: f32, left: u8, most: u8) {
    let k = |v: i32| (v as f32 * z).round() as i32;
    for i in 0..most {
        let c = if i < left { TOMATO } else { theme().panel_light };
        sprite(dc, &HEART, k(10 + i as i32 * 20), k(TITLE + 8), k(2).max(1), &|ch| (ch == b'X').then_some(c));
    }
}

/// The games: name, what it is.
pub(crate) const GAMES: [(&str, &str); 4] = [
    ("CATCH", "CATCH THE FALLING FOOD"),
    ("RUNNER", "JUMP THE ROCKS"),
    ("MEMORY", "FIND THE SIX PAIRS"),
    ("WHACK-A-BUG", "NOT THE RUBBER DUCK!"),
];

/// What a game says happened, for the sounds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Sfx {
    Good,
    Great,
    Bad,
    Over,
}

pub(crate) enum Play {
    Catch(catch::Game),
    Runner(crate::runner::Game),
    Pairs(crate::pairs::Game),
    Whack(crate::whack::Game),
}

impl Play {
    fn index(&self) -> usize {
        match self {
            Play::Catch(_) => 0,
            Play::Runner(_) => 1,
            Play::Pairs(_) => 2,
            Play::Whack(_) => 3,
        }
    }
    fn t(&self) -> f32 {
        match self {
            Play::Catch(g) => g.t,
            Play::Runner(g) => g.t,
            Play::Pairs(g) => g.t,
            Play::Whack(g) => g.t,
        }
    }
    fn over(&self) -> bool {
        match self {
            Play::Catch(g) => g.over,
            Play::Runner(g) => g.over,
            Play::Pairs(g) => g.over,
            Play::Whack(g) => g.over,
        }
    }
    fn score(&self) -> i32 {
        match self {
            Play::Catch(g) => g.score,
            Play::Runner(g) => g.score(),
            Play::Pairs(g) => g.score(),
            Play::Whack(g) => g.score,
        }
    }
    fn xp(&self) -> u32 {
        match self {
            Play::Catch(g) => g.xp(),
            Play::Runner(g) => g.xp(),
            Play::Pairs(g) => g.xp(),
            Play::Whack(g) => g.xp(),
        }
    }
    fn step(&mut self, dt: f32, inp: &mut Input) -> Vec<Sfx> {
        match self {
            Play::Catch(g) => {
                if inp.left != inp.right {
                    g.target = g.x + if inp.right { 40.0 } else { -40.0 };
                } else if let Some(x) = inp.mouse_moved.take() {
                    g.target = x;
                }
                g.step(dt)
                    .into_iter()
                    .filter_map(|e| match e {
                        catch::Ev::Caught(catch::Kind::Rock) => Some(Sfx::Bad),
                        catch::Ev::Caught(catch::Kind::Star) => Some(Sfx::Great),
                        catch::Ev::Caught(_) => Some(Sfx::Good),
                        catch::Ev::Missed => None,
                        catch::Ev::Over => Some(Sfx::Over),
                    })
                    .collect()
            }
            Play::Runner(g) => {
                if std::mem::take(&mut inp.jump) || inp.click.take().is_some() {
                    g.jump();
                }
                g.step(dt)
            }
            Play::Pairs(g) => {
                let mut ev = inp.click.take().map_or_else(Vec::new, |(x, y)| g.click(x, y));
                ev.extend(g.step(dt));
                ev
            }
            Play::Whack(g) => {
                let mut ev = inp.click.take().map_or_else(Vec::new, |(x, y)| g.click(x, y));
                ev.extend(g.step(dt));
                ev
            }
        }
    }
}

/// What the player did since the last frame, in layout units.
#[derive(Default)]
pub(crate) struct Input {
    mouse_moved: Option<f32>,
    click: Option<(f32, f32)>,
    left: bool,
    right: bool,
    jump: bool,
}

enum Screen {
    Menu,
    Scores,
    Playing { play: Play, given: Option<u32>, place: Option<usize> },
}

static WND: AtomicIsize = AtomicIsize::new(0);
static SCREEN: Mutex<Option<Screen>> = Mutex::new(None);
static INPUT: Mutex<Input> = Mutex::new(Input { mouse_moved: None, click: None, left: false, right: false, jump: false });
static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
static HOVER: AtomicIsize = AtomicIsize::new(-1);

/// Is the games window open?
pub(crate) fn is_open() -> bool {
    WND.load(Relaxed) != 0
}

/// Experience a game may still give today, out of DAILY_XP.
pub(crate) fn left_today(earned: (u32, u32), day: u32) -> u32 {
    DAILY_XP.saturating_sub(if earned.0 == day { earned.1 } else { 0 })
}

/// The pet, drawn standing on (x, y) in layout units, in a pose of its clip.
pub(crate) unsafe fn pet_at(dc: HDC, z: f32, pet: &Pet, clip: Clip, t: f32, facing: i32, feet: (f32, f32)) {
    pet_sized(dc, z, pet, clip, t, facing, feet, CELL);
}

/// The same, with each cell of the pet `cell` layout units big.
pub(crate) unsafe fn pet_sized(dc: HDC, z: f32, pet: &Pet, clip: Clip, t: f32, facing: i32, feet: (f32, f32), cell: f32) {
    let k = |v: f32| (v * z).round() as i32;
    let rig = sample(pet, clip, t, &Push::NONE);
    let grow = cell / CELL;
    let (bw, bh) = (k(120.0 * grow), k(110.0 * grow));
    const NONE: u32 = 0x00fe_01fe; // a colour no pet has: what is not the pet
    let mut px = vec![NONE; (bw * bh) as usize];
    blit(&mut Surface { px: &mut px, w: bw, h: bh }, &compose(pet, &rig), pet, &rig, (bw as f32 / 2.0, bh as f32 - k(2.0) as f32), cell * z, facing);
    let (ox, oy) = (k(feet.0) - bw / 2, k(feet.1) - bh + k(2.0));
    let swap = |c: u32| (c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff);
    for y in 0..bh {
        let row = &px[(y * bw) as usize..((y + 1) * bw) as usize];
        let mut x = 0;
        while x < bw {
            let c = row[x as usize];
            let mut e = x + 1;
            while e < bw && row[e as usize] == c {
                e += 1;
            }
            if c != NONE {
                fill(dc, ox + x, oy + y, e - x, 1, swap(c & 0xff_ffff));
            }
            x = e;
        }
    }
}

pub(crate) unsafe fn register(hinst: HINSTANCE) {
    let class = wide("PixelGameWnd");
    let wc = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinst,
        hIcon: null_mut(),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: class.as_ptr(),
    };
    RegisterClassW(&wc);
}

/// A new game `i`, for the pet there is now.
fn start(i: usize) -> Play {
    let s = ST.lock().unwrap();
    let pet = &PETS[s.pet];
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(5);
    let size = (pet.w() as f32 * CELL, pet.h() as f32 * CELL);
    match i {
        1 => Play::Runner(crate::runner::Game::new(size, pet.foods, seed)),
        2 => Play::Pairs(crate::pairs::Game::new(pet.foods, seed)),
        3 => Play::Whack(crate::whack::Game::new(seed)),
        _ => Play::Catch(catch::Game::new(size, pet.foods, seed)),
    }
}

/// Open the games window at its menu, or straight into game `game`.
pub(crate) unsafe fn open(game: Option<usize>) {
    let mut w = WND.load(Relaxed) as HWND;
    if w.is_null() {
        let wa = primary_work();
        let dpi = scales(MonitorFromPoint(POINT { x: wa.left, y: wa.top }, MONITOR_DEFAULTTOPRIMARY)).0;
        let (ww, wh) = ((W as f32 * dpi) as i32, (H as f32 * dpi) as i32);
        w = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            wide("PixelGameWnd").as_ptr(),
            wide("Pixel Pet - Games").as_ptr(),
            WS_POPUP,
            wa.left + (wa.right - wa.left - ww) / 2,
            wa.top + (wa.bottom - wa.top - wh) / 2,
            ww,
            wh,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        WND.store(w as isize, Relaxed);
        SetTimer(w, 1, 16, None);
    }
    *SCREEN.lock().unwrap() = Some(match game {
        Some(i) => Screen::Playing { play: start(i), given: None, place: None },
        None => Screen::Menu,
    });
    *LAST.lock().unwrap() = None;
    ShowWindow(w, SW_SHOW);
    SetForegroundWindow(w);
    InvalidateRect(w, null(), 0);
}

unsafe fn close(hwnd: HWND) {
    *SCREEN.lock().unwrap() = None;
    WND.store(0, Relaxed);
    DestroyWindow(hwnd);
}

unsafe fn zoom(hwnd: HWND) -> f32 {
    let mut r = NO_RECT;
    GetWindowRect(hwnd, &mut r);
    ((r.right - r.left) as f32 / W as f32).max(0.3)
}

fn close_box() -> RECT {
    rc(W - 30, 3, 24, 24)
}
fn back_box() -> RECT {
    rc(W - 62, 3, 28, 24)
}
fn tile_rect(i: usize) -> RECT {
    let (tw, th, g) = (168, 96, 10);
    let x0 = (W - 2 * tw - g) / 2;
    rc(x0 + (i as i32 % 2) * (tw + g), TITLE + 14 + (i as i32 / 2) * (th + g), tw, th)
}
fn again_box() -> RECT {
    rc(W / 2 - 110, 214, 104, 30)
}
fn menu_box() -> RECT {
    rc(W / 2 + 6, 214, 104, 30)
}
fn scores_box() -> RECT {
    rc(14, H - 34, 128, 24)
}
/// A game's table on the scores screen, two by two.
fn table_rect(i: usize) -> RECT {
    let (tw, th, g) = (168, 116, 8);
    let x0 = (W - 2 * tw - g) / 2;
    rc(x0 + (i as i32 % 2) * (tw + g), TITLE + 10 + (i as i32 / 2) * (th + g), tw, th)
}

/// A day as a short date ("2 DEC").
fn when(day: u32) -> String {
    if day == 0 {
        return "-".into();
    }
    let label = crate::tokens::day_label(day as i64);
    label.split_whitespace().skip(1).collect::<Vec<_>>().join(" ")
}

/// The little picture on each game's tile.
fn icon(i: usize, foods: [usize; 3]) -> &'static [&'static [u8]] {
    match i {
        0 => FOODS.get(foods[0]).map_or(&catch::ROCK_ART[..], |f| f.grid),
        1 => &catch::ROCK_ART,
        2 => FOODS.get(foods[1]).map_or(&catch::ROCK_ART[..], |f| f.grid),
        _ => &crate::whack::BUG,
    }
}

unsafe fn paint(hwnd: HWND) {
    let z = zoom(hwnd);
    let k = |v: i32| (v as f32 * z).round() as i32;
    let (w, h) = (k(W), k(H));
    let mut ps: PAINTSTRUCT = zeroed();
    let screen = BeginPaint(hwnd, &mut ps);
    let dc = CreateCompatibleDC(screen);
    let bmp = CreateCompatibleBitmap(screen, w, h);
    let old_bmp = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as i32);
    let mkfont = |px: i32| CreateFontW(-k(px), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3, 49, wide("Consolas").as_ptr());
    let (f14, f12, f28) = (mkfont(14), mkfont(12), mkfont(28));
    let old_font = SelectObject(dc, f14);
    let (scores, pet_i, xp_left) = {
        let s = ST.lock().unwrap();
        (s.game_scores.clone(), s.pet, left_today(s.game_xp, (local_now().0 / 1440) as u32))
    };
    let best = |i: usize| scores[i].first().map_or(0, |e| e.0);
    let pet = &PETS[pet_i];
    let hover = HOVER.load(Relaxed);

    fill(dc, 0, 0, w, h, theme().accent);
    fill(dc, k(3), k(3), w - k(6), h - k(6), theme().ink);
    fill(dc, k(3), k(3), w - k(6), k(TITLE) - k(3), theme().accent);
    let screen_ = SCREEN.lock().unwrap();
    let playing = matches!(screen_.as_ref(), Some(Screen::Playing { .. } | Screen::Scores));
    // title bar: the name, the close button, and a way back to the menu
    SetTextColor(dc, theme().ink);
    let name = match screen_.as_ref() {
        Some(Screen::Playing { play, .. }) => GAMES[play.index()].0,
        Some(Screen::Scores) => "HIGH SCORES",
        _ => "GAMES",
    };
    let mut tr = rc(k(12), 0, k(160), k(TITLE));
    text_at(dc, name, &mut tr, DT_SINGLELINE | DT_VCENTER);
    for (b, label) in [(close_box(), "X"), (back_box(), "<")].into_iter().take(if playing { 2 } else { 1 }) {
        let r = rc(k(b.left), k(b.top), k(b.right - b.left), k(b.bottom - b.top));
        fill(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, theme().ink);
        SetTextColor(dc, theme().accent);
        let mut rr = r;
        text_at(dc, label, &mut rr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
    }

    match screen_.as_ref() {
        None | Some(Screen::Menu) => {
            for (i, (name, about)) in GAMES.iter().enumerate() {
                let r = tile_rect(i);
                let r = rc(k(r.left), k(r.top), k(r.right - r.left), k(r.bottom - r.top));
                let (tw, th) = (r.right - r.left, r.bottom - r.top);
                fill(dc, r.left, r.top, tw, th, if hover == i as isize { CREAM } else { theme().panel_edge });
                fill(dc, r.left + k(3), r.top + k(3), tw - k(6), th - k(6), theme().panel);
                let a = icon(i, pet.foods);
                let p = k(4).max(1);
                sprite(dc, a, r.left + k(12), r.top + (th - a.len() as i32 * p) / 2, p, &pet_color);
                SelectObject(dc, f14);
                SetTextColor(dc, CREAM);
                let mut nr = rc(r.left + k(52), r.top + k(14), tw - k(58), k(18));
                text_at(dc, name, &mut nr, DT_SINGLELINE | DT_VCENTER);
                SelectObject(dc, f12);
                SetTextColor(dc, theme().hint);
                let mut ar = rc(r.left + k(52), r.top + k(36), tw - k(58), k(30));
                text_at(dc, about, &mut ar, DT_WORDBREAK);
                SetTextColor(dc, GREEN);
                let mut br = rc(r.left + k(52), r.bottom - k(22), tw - k(58), k(16));
                text_at(dc, &format!("BEST {}", best(i)), &mut br, DT_SINGLELINE | DT_VCENTER);
            }
            // the high scores, and how much XP games may still give today
            let b = scores_box();
            let r = rc(k(b.left), k(b.top), k(b.right - b.left), k(b.bottom - b.top));
            fill(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, if hover == 10 { CREAM } else { theme().panel_edge });
            fill(dc, r.left + k(2), r.top + k(2), r.right - r.left - k(4), r.bottom - r.top - k(4), theme().panel);
            SelectObject(dc, f12);
            SetTextColor(dc, rgb(0xff, 0xe0, 0x66));
            let mut rr = r;
            text_at(dc, "HIGH SCORES", &mut rr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
            SetTextColor(dc, if xp_left == 0 { ALERT_ORANGE } else { theme().hint });
            let mut fr = rc(k(b.right + 8), k(b.top), w - k(b.right + 18), k(24));
            let foot = if xp_left == 0 { "TODAY'S GAME XP IS USED UP. PLAY FOR FUN!".to_string() } else { format!("GAMES CAN GIVE {xp_left} MORE XP TODAY") };
            text_at(dc, &foot, &mut fr, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
        Some(Screen::Scores) => {
            // each game's table: a box each, two by two
            for (i, (name, _)) in GAMES.iter().enumerate() {
                let r = table_rect(i);
                let r = rc(k(r.left), k(r.top), k(r.right - r.left), k(r.bottom - r.top));
                let (tw, th) = (r.right - r.left, r.bottom - r.top);
                fill(dc, r.left, r.top, tw, th, theme().panel_edge);
                fill(dc, r.left + k(3), r.top + k(3), tw - k(6), th - k(6), theme().panel);
                SelectObject(dc, f12);
                SetTextColor(dc, CREAM);
                let mut nr = rc(r.left + k(10), r.top + k(6), tw - k(20), k(16));
                text_at(dc, name, &mut nr, DT_SINGLELINE | DT_VCENTER);
                if scores[i].is_empty() {
                    SetTextColor(dc, theme().dim);
                    let mut er = rc(r.left + k(10), r.top + k(30), tw - k(20), k(16));
                    text_at(dc, "NO SCORES YET", &mut er, DT_SINGLELINE | DT_VCENTER);
                }
                for (n, (sc, day)) in scores[i].iter().enumerate() {
                    let y = r.top + k(26 + n as i32 * 16);
                    SetTextColor(dc, if n == 0 { rgb(0xff, 0xe0, 0x66) } else { theme().hint });
                    let mut lr = rc(r.left + k(10), y, tw - k(20), k(16));
                    text_at(dc, &format!("{}. {sc}", n + 1), &mut lr, DT_SINGLELINE | DT_VCENTER);
                    SetTextColor(dc, theme().dim);
                    let mut dr = rc(r.left + k(10), y, tw - k(20), k(16));
                    text_at(dc, &when(*day), &mut dr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
                }
            }
        }
        Some(Screen::Playing { play, given, place }) => {
            SetTextColor(dc, theme().ink);
            let mut sr = rc(k(110), 0, k(W - 180), k(TITLE));
            text_at(dc, &format!("SCORE {}   BEST {}", play.score(), best(play.index()).max(play.score().max(0) as u32)), &mut sr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
            // the field
            let sky = rig::mix(theme().ink, UP_BLUE, 0.18);
            fill(dc, k(3), k(TITLE), w - k(6), k(GROUND - TITLE), sky);
            fill(dc, k(3), k(GROUND), w - k(6), h - k(GROUND) - k(3), rgb(0x5c, 0xb8, 0x50));
            fill(dc, k(3), k(GROUND), w - k(6), k(4), rgb(0x4c, 0x94, 0x4e));
            if !matches!(play, Play::Runner(_)) {
                for (sx, sy) in [(40, 60), (120, 48), (210, 80), (300, 56), (350, 110), (80, 130), (260, 140)] {
                    fill(dc, k(sx), k(sy), k(2), k(2), rig::mix(sky, CREAM, 0.4));
                }
            }
            match play {
                Play::Catch(g) => catch::draw(dc, z, g, pet),
                Play::Runner(g) => crate::runner::draw(dc, z, g, pet),
                Play::Pairs(g) => {
                    crate::pairs::draw(dc, z, g);
                    // the clock, top left: it gets more for every board cleared
                    SelectObject(dc, f14);
                    let left = g.left().ceil() as i32;
                    SetTextColor(dc, if left <= 10 { TOMATO } else { CREAM });
                    let mut r = rc(k(10), k(TITLE + 2), k(80), k(14));
                    text_at(dc, &format!("TIME {left}"), &mut r, DT_SINGLELINE | DT_VCENTER);
                }
                Play::Whack(g) => crate::whack::draw(dc, z, g, pet),
            }
            if play.t() < 0.0 {
                SelectObject(dc, f28);
                SetTextColor(dc, CREAM);
                let mut r = rc(0, k(100), w, k(40));
                text_at(dc, if play.t() < -0.5 { "READY?" } else { "GO!" }, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                SelectObject(dc, f12);
                SetTextColor(dc, theme().hint);
                let how = ["CATCH THE FOOD: A MISS COSTS A HEART", "SPACE, UP OR CLICK TO JUMP (TWICE IN THE AIR)", "CLEAR A BOARD FOR MORE TIME", "SQUASH BUGS. LEAVE THE DUCK ALONE"][play.index()];
                let mut r = rc(0, k(140), w, k(20));
                text_at(dc, how, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
            } else if play.over() {
                let (bx, by, bw2, bh2) = (k(W / 2 - 130), k(TITLE + 10), k(260), k(H - TITLE - 22));
                fill(dc, bx, by, bw2, bh2, theme().accent);
                fill(dc, bx + k(3), by + k(3), bw2 - k(6), bh2 - k(6), theme().ink);
                SelectObject(dc, f28);
                SetTextColor(dc, CREAM);
                let mut r = rc(bx, by + k(6), bw2, k(34));
                let head = match place {
                    Some(0) => "NEW BEST!",
                    Some(_) => "HIGH SCORE!",
                    None if matches!(play, Play::Pairs(_)) => "TIME!",
                    None => "GAME OVER",
                };
                text_at(dc, head, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                SelectObject(dc, f14);
                SetTextColor(dc, GREEN);
                let mut r = rc(bx, by + k(40), bw2, k(18));
                text_at(dc, &format!("SCORE {}", play.score()), &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                // the table, this score marked
                SelectObject(dc, f12);
                let list = &scores[play.index()];
                for n in 0..KEEP {
                    let y = by + k(62 + n as i32 * 15);
                    let mine = *place == Some(n);
                    if mine {
                        fill(dc, bx + k(40), y, bw2 - k(80), k(15), rig::mix(theme().ink, rgb(0xff, 0xe0, 0x66), 0.25));
                    }
                    SetTextColor(dc, if mine { rgb(0xff, 0xe0, 0x66) } else if n < list.len() { CREAM } else { theme().dim });
                    let (sc, day) = list.get(n).map_or(("-".to_string(), String::new()), |(s, d)| (s.to_string(), when(*d)));
                    let mut lr = rc(bx + k(48), y, bw2 - k(96), k(15));
                    text_at(dc, &format!("{}. {sc}", n + 1), &mut lr, DT_SINGLELINE | DT_VCENTER);
                    let mut dr = rc(bx + k(48), y, bw2 - k(96), k(15));
                    text_at(dc, &day, &mut dr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
                }
                SetTextColor(dc, theme().hint);
                let mut r = rc(bx, by + k(62 + KEEP as i32 * 15 + 2), bw2, k(16));
                let xp_text = match given {
                    Some(0) if play.xp() > 0 => "NO MORE GAME XP TODAY".to_string(),
                    Some(n) => format!("+{n} XP"),
                    None => String::new(),
                };
                text_at(dc, &xp_text, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                for (b, label, bg) in [(again_box(), "AGAIN", BTN_GREEN), (menu_box(), "GAMES", theme().panel_light)] {
                    let r = rc(k(b.left), k(b.top), k(b.right - b.left), k(b.bottom - b.top));
                    fill(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, theme().panel_edge);
                    fill(dc, r.left + k(2), r.top + k(2), r.right - r.left - k(4), r.bottom - r.top - k(4), bg);
                    SetTextColor(dc, CREAM);
                    let mut rr = r;
                    text_at(dc, label, &mut rr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                }
            }
        }
    }
    drop(screen_);

    BitBlt(screen, 0, 0, w, h, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old_font);
    DeleteObject(f14);
    DeleteObject(f12);
    DeleteObject(f28);
    SelectObject(dc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(hwnd, &ps);
}

/// A frame: the game moves on, sounds for what happened, the experience and the best at the end.
unsafe fn frame(hwnd: HWND) {
    let now = std::time::Instant::now();
    let dt = {
        let mut last = LAST.lock().unwrap();
        let dt = last.map_or(0.016, |l| now.duration_since(l).as_secs_f32()).min(0.05);
        *last = Some(now);
        dt
    };
    let mut ended: Option<(usize, i32, u32)> = None;
    let ev = {
        let mut sc = SCREEN.lock().unwrap();
        let Some(Screen::Playing { play, .. }) = sc.as_mut() else { return };
        let ev = play.step(dt, &mut INPUT.lock().unwrap());
        if ev.contains(&Sfx::Over) {
            ended = Some((play.index(), play.score(), play.xp()));
        }
        ev
    };
    for e in &ev {
        match e {
            Sfx::Good => sound::play(Sound::Eat),
            Sfx::Great => sound::play(Sound::Happy),
            Sfx::Bad => sound::play(Sound::Hit),
            Sfx::Over => {}
        }
    }
    if let Some((i, score, xp)) = ended {
        let (given, place) = {
            let mut s = ST.lock().unwrap();
            let day = (local_now().0 / 1440) as u32;
            let place = record(&mut s.game_scores[i], score, day);
            let give = xp.min(left_today(s.game_xp, day));
            s.game_xp = (day, if s.game_xp.0 == day { s.game_xp.1 } else { 0 } + give);
            if give > 0 {
                body::gain(&mut s, give);
            }
            save_cfg(&s);
            (give, place)
        };
        sound::play(if place.is_some() { Sound::Level } else { Sound::Done });
        if let Some(Screen::Playing { given: g, place: p, .. }) = SCREEN.lock().unwrap().as_mut() {
            *g = Some(given);
            *p = place;
        }
    }
    InvalidateRect(hwnd, null(), 0);
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (mx, my) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            let still = matches!(SCREEN.lock().unwrap().as_ref(), Some(Screen::Menu | Screen::Scores));
            if still {
                InvalidateRect(hwnd, null(), 0);
            } else {
                frame(hwnd);
            }
            0
        }
        WM_NCHITTEST => {
            // the title bar drags the window, except its buttons
            let mut p = POINT { x: mx, y: my };
            ScreenToClient(hwnd, &mut p);
            let z = zoom(hwnd);
            let (x, y) = ((p.x as f32 / z) as i32, (p.y as f32 / z) as i32);
            if y < TITLE && !contains(&close_box(), x, y) && !contains(&back_box(), x, y) { 2 } else { 1 }
        }
        WM_MOUSEMOVE => {
            let z = zoom(hwnd);
            let (x, y) = (mx as f32 / z, my as f32 / z);
            INPUT.lock().unwrap().mouse_moved = Some(x);
            let over = (0..GAMES.len()).find(|&i| contains(&tile_rect(i), x as i32, y as i32)).map_or(-1, |i| i as isize);
            let over = if contains(&scores_box(), x as i32, y as i32) { 10 } else { over };
            HOVER.store(over, Relaxed);
            0
        }
        WM_LBUTTONDOWN => {
            let z = zoom(hwnd);
            let (x, y) = (mx as f32 / z, my as f32 / z);
            let (xi, yi) = (x as i32, y as i32);
            if contains(&close_box(), xi, yi) {
                close(hwnd);
                return 0;
            }
            let mut sc = SCREEN.lock().unwrap();
            match sc.as_mut() {
                Some(Screen::Scores) => {
                    if contains(&back_box(), xi, yi) {
                        *sc = Some(Screen::Menu);
                    }
                }
                Some(Screen::Menu) | None => {
                    if contains(&scores_box(), xi, yi) {
                        *sc = Some(Screen::Scores);
                    } else if let Some(i) = (0..GAMES.len()).find(|&i| contains(&tile_rect(i), xi, yi)) {
                        drop(sc);
                        let play = start(i);
                        *SCREEN.lock().unwrap() = Some(Screen::Playing { play, given: None, place: None });
                        *LAST.lock().unwrap() = None;
                    }
                }
                Some(Screen::Playing { play, .. }) => {
                    if contains(&back_box(), xi, yi) || (play.over() && contains(&menu_box(), xi, yi)) {
                        *sc = Some(Screen::Menu);
                    } else if play.over() && contains(&again_box(), xi, yi) {
                        let i = play.index();
                        drop(sc);
                        let play = start(i);
                        *SCREEN.lock().unwrap() = Some(Screen::Playing { play, given: None, place: None });
                        *LAST.lock().unwrap() = None;
                    } else if y > TITLE as f32 {
                        INPUT.lock().unwrap().click = Some((x, y));
                    }
                }
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_KEYDOWN | WM_KEYUP => {
            let down = msg == WM_KEYDOWN;
            let key = wp as u16;
            let mut inp = INPUT.lock().unwrap();
            if key == VK_LEFT || key == b'A' as u16 {
                inp.left = down;
            } else if key == VK_RIGHT || key == b'D' as u16 {
                inp.right = down;
            } else if down && (key == VK_SPACE || key == VK_UP || key == b'W' as u16) {
                inp.jump = true;
            } else if down && key == VK_ESCAPE {
                drop(inp);
                close(hwnd);
            }
            0
        }
        WM_CLOSE => {
            close(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_give_at_most_thirty_xp_a_day_and_a_new_day_starts_again() {
        assert_eq!(left_today((0, 0), 100), 30);
        assert_eq!(left_today((100, 22), 100), 8);
        assert_eq!(left_today((100, 30), 100), 0);
        assert_eq!(left_today((99, 30), 100), 30);
    }

    #[test]
    fn the_table_keeps_the_five_best_best_first() {
        let mut l = Vec::new();
        assert_eq!(record(&mut l, 0, 1), None, "nothing for nothing");
        assert_eq!(record(&mut l, 10, 1), Some(0));
        assert_eq!(record(&mut l, 30, 2), Some(0));
        assert_eq!(record(&mut l, 20, 3), Some(1));
        for s in [5, 4, 3] {
            record(&mut l, s, 4);
        }
        assert_eq!(l.iter().map(|e| e.0).collect::<Vec<_>>(), vec![30, 20, 10, 5, 4]);
        assert_eq!(record(&mut l, 2, 5), None, "too low for the table");
        assert_eq!(record(&mut l, 25, 5), Some(1));
        assert_eq!(l.len(), KEEP);
        let mut all: [Vec<(u32, u32)>; 4] = Default::default();
        all[0] = l.clone();
        all[3] = vec![(7, 20_000)];
        assert_eq!(scores_from(&scores_text(&all)), all, "it survives the settings file");
        assert_eq!(scores_from("junk|1@2 x@y 3@4|"), [vec![], vec![(3, 4), (1, 2)], vec![], vec![]]);
    }

    #[test]
    fn the_menu_tiles_and_buttons_fit_the_window() {
        for i in 0..GAMES.len() {
            let r = tile_rect(i);
            assert!(r.left >= 4 && r.right <= W - 4 && r.top >= TITLE && r.bottom <= H - 28, "tile {i}");
        }
        for i in 0..GAMES.len() {
            let a = table_rect(i);
            assert!(a.left >= 4 && a.right <= W - 4 && a.top >= TITLE && a.bottom <= H - 4, "table {i}");
            assert!(26 + KEEP as i32 * 16 <= a.bottom - a.top, "five lines fit");
            for j in i + 1..GAMES.len() {
                let b = table_rect(j);
                assert!(a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top, "tables {i} and {j}");
            }
        }
        for b in [again_box(), menu_box(), close_box(), back_box(), scores_box()] {
            assert!(b.left >= 0 && b.right <= W && b.bottom <= H);
        }
        assert!(back_box().right <= close_box().left);
    }
}
