//! The welcome tour: a window that walks someone new through the pet, a page at a time, on first run
//! (and from Settings > Keys and startup > Replay intro). Some pages ask them to try a thing for real
//! (open the hub, add a task, start focus, open the stats or the games) and tick it off when they do.
//! While it is open the hub explains its tiles, and the pet keeps its chatter for later.

use crate::prelude::*;

/// The window in layout units (times the screen's scale).
const W: i32 = 520;
const H: i32 = 340;
const TITLE: i32 = 30;
/// Experience for seeing it to the end, the first time.
const XP_DONE: u32 = 20;

/// What a page asks them to try.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Goal {
    Hub,
    Task,
    Focus,
    Stats,
    Games,
}

/// A page: its title, what it says, its picture (None = the pet itself), its colour, and what to try.
pub(crate) struct Page {
    pub title: &'static str,
    pub text: &'static str,
    pub icon: Option<&'static [&'static [u8]]>,
    pub accent: u32,
    pub goal: Option<(Goal, &'static str)>,
}

/// The pages. Ctrl+Alt+X in the words is shown as the key the user really has for it (keys.rs).
pub(crate) fn pages() -> [Page; 11] {
    [
        Page {
            title: "HI, I'M YOUR PET!",
            text: "I live on top of your windows. I keep you on task, remind you of things, help you focus, and level up as you look after me. This tour takes about two minutes.",
            icon: None,
            accent: PINK,
            goal: None,
        },
        Page {
            title: "TOUCH ME",
            text: "Click me to open my hub. Move the mouse over me to stroke me. Drag me to pick me up, and let go to throw me. Food drops right at your mouse pointer with {feed}.",
            icon: None,
            accent: TOMATO,
            goal: Some((Goal::Hub, "CLICK ME TO OPEN MY HUB")),
        },
        Page {
            title: "THE HUB",
            text: "It has six parts. PET: feed me, nap, games, garden. LOOKS: my character, hats, theme, make your own. WORK: tasks, focus, stats. TOOLS: calculator, notes, clipboard. SHOW: what I display. SETTINGS: how I behave. {hub} opens it too.",
            icon: Some(&ICON_PETS),
            accent: UP_BLUE,
            goal: None,
        },
        Page {
            title: "TASKS AND REMINDERS",
            text: "Press {task} and type like you talk: \"call mom tomorrow 5pm\", \"stretch in 45m\", \"gym every monday 7am\". I remind you when it is time. Shift+Enter adds a subtask.",
            icon: Some(&ICON_TASKS),
            accent: GREEN,
            goal: Some((Goal::Task, "ADD ANY TASK")),
        },
        Page {
            title: "FOCUS",
            text: "{focus} starts focus mode: a pomodoro timer with your tasks beside it. I read quietly while you work, nudge you if you drift to a distracting site, and every round counts toward your daily goal.",
            icon: Some(&ICON_FOCUS),
            accent: TOMATO,
            goal: Some((Goal::Focus, "START FOCUS MODE")),
        },
        Page {
            title: "LOOK AFTER ME",
            text: "Feeding me, watering the garden, finishing tasks and focus rounds all earn XP. Levels go all the way to 100 and bring hats, things for my room, trails that follow me, and titles.",
            icon: Some(&ICON_HAT),
            accent: rgb(0xff, 0xe0, 0x66),
            goal: None,
        },
        Page {
            title: "PLAY",
            text: "Four short games: Catch, Runner, Memory and Whack-a-Bug. Find them in the hub under PET, or press PLAY on the timer in a break. They give a little XP too, up to 30 a day.",
            icon: Some(&ICON_TRICK),
            accent: PINK,
            goal: Some((Goal::Games, "OPEN THE GAMES")),
        },
        Page {
            title: "STATS",
            text: "{stats} shows your focus, streaks, screen time and more, and a History page with a heatmap, when your day starts and ends, and your records.",
            icon: Some(&ICON_RECAP),
            accent: GREEN,
            goal: Some((Goal::Stats, "OPEN YOUR STATS")),
        },
        Page {
            title: "MAKE ME YOURS",
            text: "Forty characters, five themes and plenty of hats. In LOOKS, MAKE ONE lets you draw your own character, or turn a photo into one. Drop a .petpack file on me to add more.",
            icon: Some(&ICON_PEN),
            accent: ALERT_ORANGE,
            goal: None,
        },
        Page {
            title: "KEYS AND QUIET",
            text: "{hub} hub, {task} task, {focus} focus, {stats} stats, {feed} feed. {small} makes me small and quiet, {hide} hides me. I hide by myself when a game or film goes fullscreen.",
            icon: Some(&ICON_OPTS),
            accent: UP_BLUE,
            goal: None,
        },
        Page {
            title: "ALL SET!",
            text: "That's everything you need. You can take this tour again from SETTINGS, KEYS AND STARTUP, REPLAY INTRO. Have a good day, and don't forget to feed me!",
            icon: None,
            accent: GREEN,
            goal: None,
        },
    ]
}

/// A page's words, with the keys the user really has.
pub(crate) fn words(text: &str, keys: &keys::Keys) -> String {
    let key = |id: usize| {
        let l = keys::label_of(keys, id);
        if l == "NONE" { "its key".to_string() } else { l.replace("CTL+", "Ctrl+").replace("ALT+", "Alt+").replace("OPT+", "Opt+") }
    };
    text.replace("{task}", &key(1))
        .replace("{focus}", &key(2))
        .replace("{stats}", &key(3))
        .replace("{small}", &key(4))
        .replace("{hide}", &key(5))
        .replace("{hub}", &key(6))
        .replace("{feed}", &key(7))
}

struct Tour {
    page: usize,
    tasks_at_start: usize, // to see a new task
    done: [bool; 11],      // pages whose goal was reached
    t: f32,
}

static WND: AtomicIsize = AtomicIsize::new(0);
static TOUR: Mutex<Option<Tour>> = Mutex::new(None);
static HOVER: AtomicIsize = AtomicIsize::new(-1);

pub(crate) fn is_open() -> bool {
    WND.load(Relaxed) != 0
}

pub(crate) unsafe fn register(hinst: HINSTANCE) {
    let class = wide("PixelTourWnd");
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

/// Show the tour from its first page.
pub(crate) unsafe fn open() {
    let mut w = WND.load(Relaxed) as HWND;
    if w.is_null() {
        let wa = primary_work();
        let dpi = scales(MonitorFromPoint(POINT { x: wa.left, y: wa.top }, MONITOR_DEFAULTTOPRIMARY)).0;
        let (ww, wh) = ((W as f32 * dpi) as i32, (H as f32 * dpi) as i32);
        w = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            wide("PixelTourWnd").as_ptr(),
            wide("Pixel Pet - Welcome").as_ptr(),
            WS_POPUP,
            wa.left + (wa.right - wa.left - ww) / 2,
            wa.top + (wa.bottom - wa.top - wh) / 3,
            ww,
            wh,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        WND.store(w as isize, Relaxed);
        SetTimer(w, 1, 60, None);
    }
    let tasks = ST.lock().unwrap().todos.len();
    *TOUR.lock().unwrap() = Some(Tour { page: 0, tasks_at_start: tasks, done: [false; 11], t: 0.0 });
    ShowWindow(w, SW_SHOW);
    SetForegroundWindow(w);
    InvalidateRect(w, null(), 0);
}

/// The tour is over (finished, skipped or closed): the pet may talk again; seeing it all gives some XP.
unsafe fn close(hwnd: HWND, finished: bool) {
    *TOUR.lock().unwrap() = None;
    WND.store(0, Relaxed);
    DestroyWindow(hwnd);
    let mut s = ST.lock().unwrap();
    let first = s.intro != intro::DONE && s.xp < 100;
    s.intro = intro::DONE;
    s.intro_wait = intro::COOLDOWN;
    if finished {
        if first {
            body::gain(&mut s, XP_DONE);
        }
        say_text(&mut s, "Tour done! Click me any time.", 10);
    }
    save_cfg(&s);
}

unsafe fn zoom(hwnd: HWND) -> f32 {
    let mut r = NO_RECT;
    GetWindowRect(hwnd, &mut r);
    ((r.right - r.left) as f32 / W as f32).max(0.3)
}

// buttons, in layout units
const CLOSE: isize = 1;
const BACK: isize = 2;
const NEXT: isize = 3;
const SKIP: isize = 4;

fn button(b: isize) -> RECT {
    match b {
        CLOSE => rc(W - 30, 3, 24, 24),
        BACK => rc(W - 250, H - 44, 100, 30),
        NEXT => rc(W - 142, H - 44, 126, 30),
        SKIP => rc(16, H - 40, 90, 22),
        _ => NO_RECT,
    }
}

/// Has the page's goal been reached, now?
unsafe fn reached(g: Goal, tasks_at_start: usize) -> bool {
    match g {
        Goal::Hub => ST.lock().unwrap().menu,
        Goal::Task => ST.lock().unwrap().todos.len() > tasks_at_start,
        Goal::Focus => ST.lock().unwrap().focus,
        Goal::Stats => {
            let st = hw(&STATS_WND);
            !st.is_null() && IsWindowVisible(st) != 0
        }
        Goal::Games => arcade::is_open(),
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
    let mkfont = |px: i32, weight: i32| CreateFontW(-k(px), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 3, 49, wide("Consolas").as_ptr());
    let (f20, f14, f13, f12) = (mkfont(20, 700), mkfont(14, 700), mkfont(13, 400), mkfont(12, 700));
    let old_font = SelectObject(dc, f14);
    let (page, done, t) = TOUR.lock().unwrap().as_ref().map_or((0, [false; 11], 0.0), |r| (r.page, r.done, r.t));
    let all = pages();
    let p = &all[page.min(all.len() - 1)];
    let (keys_now, pet_i) = {
        let s = ST.lock().unwrap();
        (s.keys, s.pet)
    };
    let hover = HOVER.load(Relaxed);

    // frame and title bar
    fill(dc, 0, 0, w, h, p.accent);
    fill(dc, k(3), k(3), w - k(6), h - k(6), theme().ink);
    fill(dc, k(3), k(3), w - k(6), k(TITLE) - k(3), p.accent);
    SetTextColor(dc, theme().ink);
    let mut tr = rc(k(12), 0, k(300), k(TITLE));
    text_at(dc, "WELCOME TO PIXEL PET", &mut tr, DT_SINGLELINE | DT_VCENTER);
    let mut pr = rc(k(W - 140), 0, k(100), k(TITLE));
    text_at(dc, &format!("{} / {}", page + 1, all.len()), &mut pr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
    let c = button(CLOSE);
    let c = rc(k(c.left), k(c.top), k(24), k(24));
    fill(dc, c.left, c.top, c.right - c.left, c.bottom - c.top, theme().ink);
    SetTextColor(dc, p.accent);
    let mut cr = c;
    text_at(dc, "X", &mut cr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);

    // the picture: the pet itself, or the page's icon, in a box on the left
    let (bx, by, bs) = (16, TITLE + 16, 150);
    fill(dc, k(bx), k(by), k(bs), k(bs), theme().panel_edge);
    fill(dc, k(bx + 3), k(by + 3), k(bs - 6), k(bs - 6), theme().panel);
    match p.icon {
        None => {
            let clip = match page {
                0 => Clip::Wave,
                1 => Clip::Love,
                _ => Clip::Cheer,
            };
            let pet = &PETS[pet_i];
            arcade::pet_sized(dc, z, pet, clip, t % clip.secs().unwrap_or(2.0).max(0.5), 1, ((bx + bs / 2) as f32, (by + bs - 12) as f32), 4.0);
        }
        Some(icon) => {
            let dot = k(12).max(1);
            let (iw, ih) = (icon[0].len() as i32 * dot, icon.len() as i32 * dot);
            let bob = ((t * 2.5).sin() * k(3) as f32) as i32;
            sprite(dc, icon, k(bx + bs / 2) - iw / 2, k(by + bs / 2) - ih / 2 + bob, dot, &|c| (c == b'X').then_some(p.accent));
        }
    }

    // the words
    let (tx, tw) = (bx + bs + 18, W - (bx + bs + 18) - 16);
    SelectObject(dc, f20);
    SetTextColor(dc, p.accent);
    let mut r = rc(k(tx), k(TITLE + 14), k(tw), k(28));
    text_at(dc, p.title, &mut r, DT_SINGLELINE | DT_VCENTER);
    SelectObject(dc, f13);
    SetTextColor(dc, CREAM);
    let body = keys::named(&words(p.text, &keys_now));
    let mut r = rc(k(tx), k(TITLE + 48), k(tw), k(150));
    text_at(dc, &body, &mut r, DT_WORDBREAK);

    // what to try, ticked off when done
    if let Some((_, what)) = p.goal {
        let ok = done[page];
        let (gx, gy, gw, gh) = (k(tx), k(TITLE + 206), k(tw), k(32));
        fill(dc, gx, gy, gw, gh, if ok { GREEN } else { theme().panel_edge });
        fill(dc, gx + k(2), gy + k(2), gw - k(4), gh - k(4), theme().panel);
        let bs2 = k(16);
        fill(dc, gx + k(10), gy + (gh - bs2) / 2, bs2, bs2, CREAM);
        fill(dc, gx + k(12), gy + (gh - bs2) / 2 + k(2), bs2 - k(4), bs2 - k(4), if ok { GREEN } else { theme().panel });
        SelectObject(dc, f12);
        SetTextColor(dc, if ok { GREEN } else { CREAM });
        let mut r = rc(gx + k(34), gy, gw - k(40), gh);
        let label = if ok { format!("NICE! {what}: DONE") } else { format!("TRY IT: {what}") };
        text_at(dc, &label, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }

    // where it is: a dot a page
    let dots = all.len() as i32;
    let dx0 = k(bx + bs / 2) - (dots * k(10)) / 2;
    for i in 0..dots {
        let c = if i as usize == page { p.accent } else if (i as usize) < page { CREAM } else { theme().panel_light };
        fill(dc, dx0 + i * k(10), k(TITLE + bs + 30), k(6), k(6), c);
    }

    // buttons
    SelectObject(dc, f14);
    let last = page + 1 == all.len();
    for (b, label, bg, show) in [
        (BACK, "BACK", theme().panel_light, page > 0),
        (NEXT, if last { "FINISH" } else if page == 0 { "START" } else { "NEXT" }, BTN_GREEN, true),
    ] {
        if !show {
            continue;
        }
        let r = button(b);
        let r = rc(k(r.left), k(r.top), k(r.right - r.left), k(r.bottom - r.top));
        fill(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, if hover == b { CREAM } else { theme().panel_edge });
        fill(dc, r.left + k(2), r.top + k(2), r.right - r.left - k(4), r.bottom - r.top - k(4), bg);
        SetTextColor(dc, CREAM);
        let mut rr = r;
        text_at(dc, label, &mut rr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
    }
    if !last {
        SelectObject(dc, f12);
        SetTextColor(dc, if hover == SKIP { CREAM } else { theme().dim });
        let r = button(SKIP);
        let mut rr = rc(k(r.left), k(r.top), k(r.right - r.left), k(r.bottom - r.top));
        text_at(dc, "SKIP TOUR", &mut rr, DT_SINGLELINE | DT_VCENTER);
    }

    BitBlt(screen, 0, 0, w, h, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old_font);
    for f in [f20, f14, f13, f12] {
        DeleteObject(f);
    }
    SelectObject(dc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(hwnd, &ps);
}

/// Turn to page `to` (it stays inside the tour).
fn turn(to: usize) {
    if let Some(r) = TOUR.lock().unwrap().as_mut() {
        r.page = to.min(pages().len() - 1);
        r.t = 0.0;
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (mx, my) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
    let hit = |x: i32, y: i32| [CLOSE, BACK, NEXT, SKIP].into_iter().find(|b| contains(&button(*b), x, y)).unwrap_or(-1);
    match msg {
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            // the picture moves, and a goal is ticked off when it is reached
            let (page, start) = match TOUR.lock().unwrap().as_mut() {
                Some(r) => {
                    r.t += 0.06;
                    (r.page, r.tasks_at_start)
                }
                None => return 0,
            };
            if let Some((g, _)) = pages()[page].goal {
                if reached(g, start) {
                    let mut tour = TOUR.lock().unwrap();
                    if let Some(r) = tour.as_mut().filter(|r| !r.done[page]) {
                        r.done[page] = true;
                        drop(tour);
                        sound::play(Sound::Happy);
                    }
                }
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_NCHITTEST => {
            let mut p = POINT { x: mx, y: my };
            ScreenToClient(hwnd, &mut p);
            let z = zoom(hwnd);
            let (x, y) = ((p.x as f32 / z) as i32, (p.y as f32 / z) as i32);
            if y < TITLE && hit(x, y) != CLOSE { 2 } else { 1 }
        }
        WM_MOUSEMOVE => {
            let z = zoom(hwnd);
            HOVER.store(hit((mx as f32 / z) as i32, (my as f32 / z) as i32), Relaxed);
            0
        }
        WM_LBUTTONDOWN => {
            let z = zoom(hwnd);
            let page = TOUR.lock().unwrap().as_ref().map_or(0, |r| r.page);
            let last = page + 1 == pages().len();
            match hit((mx as f32 / z) as i32, (my as f32 / z) as i32) {
                CLOSE | SKIP => close(hwnd, false),
                BACK if page > 0 => turn(page - 1),
                NEXT if last => close(hwnd, true),
                NEXT => turn(page + 1),
                _ => {}
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_KEYDOWN => {
            let page = TOUR.lock().unwrap().as_ref().map_or(0, |r| r.page);
            match wp as u16 {
                VK_RIGHT | VK_RETURN | VK_SPACE => {
                    if page + 1 == pages().len() {
                        close(hwnd, true);
                    } else {
                        turn(page + 1);
                    }
                }
                VK_LEFT if page > 0 => turn(page - 1),
                VK_ESCAPE => close(hwnd, false),
                _ => {}
            }
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_CLOSE => {
            close(hwnd, false);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_fits_and_names_real_keys() {
        let keys = keys::defaults();
        for p in pages() {
            assert!(p.title.len() <= 22, "{}", p.title);
            let text = words(p.text, &keys);
            assert!(!text.contains('{'), "a key was not filled in: {text}");
            assert!(text.len() <= 260, "too long for the page ({}): {}", text.len(), p.title);
            if let Some((_, what)) = p.goal {
                assert!(what.len() <= 26, "{what}");
            }
        }
        assert!(words("{task}", &keys).contains('T'));
    }

    #[test]
    fn the_buttons_fit_and_do_not_overlap() {
        let all = [CLOSE, BACK, NEXT, SKIP];
        for (i, a) in all.iter().enumerate() {
            let r = button(*a);
            assert!(r.left >= 0 && r.right <= W && r.bottom <= H, "button {a}");
            for b in &all[i + 1..] {
                let o = button(*b);
                assert!(r.right <= o.left || o.right <= r.left || r.bottom <= o.top || o.bottom <= r.top);
            }
        }
    }

    #[test]
    fn it_tries_the_main_things_and_ends_with_a_goodbye() {
        let goals: Vec<Goal> = pages().iter().filter_map(|p| p.goal.map(|g| g.0)).collect();
        for g in [Goal::Hub, Goal::Task, Goal::Focus, Goal::Stats, Goal::Games] {
            assert!(goals.contains(&g), "{g:?}");
        }
        assert!(pages().last().unwrap().goal.is_none());
        assert!(pages().first().unwrap().icon.is_none(), "the first page shows the pet itself");
    }
}
