//! The stats window.

use crate::prelude::*;

// ======================================================================
// stats window (custom pixel-drawn, like the todo window)
// ======================================================================

/// Two columns side by side: focus on the left, you and your PC on the right. It opens like this.
pub(crate) const STATS_W: i32 = 946;
pub(crate) const STATS_H: i32 = 496;
/// One column, for a tall narrow window: the right-hand cards go under the left-hand ones.
pub(crate) const TALL_W: i32 = 480;
pub(crate) const TALL_H: i32 = 892;
pub(crate) const RANGES: [(u32, &str); 3] = [(7, "7D"), (14, "14D"), (30, "30D")];
const PAD: i32 = 14;
const COL_GAP: i32 = 14;
/// In one column the right-hand cards move down by this much, to sit under the left-hand ones.
const DOWN: i32 = 450 - 42;
/// The smallest the window can be made, at 100% scale.
const MIN_W: i32 = 320;
const MIN_H: i32 = 300;

/// How the stats fill a window `w` x `h` pixels big: everything is drawn `z` times its layout
/// size, in two columns or one (whichever comes out bigger), and stretched across the width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    pub z: f32,
    pub lw: i32, // the window's width in layout units
    pub wide: bool,
}

pub(crate) fn fit(w: i32, h: i32) -> Fit {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let two = (w / STATS_W as f32).min(h / STATS_H as f32);
    let one = (w / TALL_W as f32).min(h / TALL_H as f32);
    let (z, wide) = if two >= one { (two, true) } else { (one, false) };
    let z = z.max(0.05);
    Fit { z, lw: ((w / z) as i32).max(if wide { STATS_W } else { TALL_W }), wide }
}

pub(crate) fn scaler(z: f32) -> impl Fn(i32) -> i32 {
    move |v: i32| (v as f32 * z).round() as i32
}

pub(crate) struct SLay {
    pub close: RECT,
    pub ranges: [RECT; 3],
    pub tabs: [RECT; 2], // OVERVIEW and HISTORY, in the title bar
    pub title_h: i32,
    /// x and width of the left column (focus) and the right one (you and your PC), in layout
    /// units; in one column both are the same.
    pub left: (i32, i32),
    pub right: (i32, i32),
    /// How far down the right-hand cards sit from where they are in two columns.
    pub down: i32,
}

/// Does a press here drag the window? The title bar does, except its buttons: the close button and
/// the tabs (a press that drags never reaches the window as a click).
pub(crate) fn drags(l: &SLay, x: i32, y: i32) -> bool {
    let button = contains(&l.close, x, y) || l.tabs.iter().any(|t| contains(t, x, y));
    y < l.title_h && !button
}

/// The pages and their tabs.
pub(crate) const PAGES: [&str; 2] = ["OVERVIEW", "HISTORY"];

pub(crate) fn slay(k: &dyn Fn(i32) -> i32, f: Fit) -> SLay {
    let (left, right, down) = if f.wide {
        let cw = (f.lw - 2 * PAD - COL_GAP) / 2;
        ((PAD, cw), (PAD + cw + COL_GAP, f.lw - 2 * PAD - COL_GAP - cw), 0)
    } else {
        ((PAD, f.lw - 2 * PAD), (PAD, f.lw - 2 * PAD), DOWN)
    };
    let mut ranges = [NO_RECT; 3];
    for (i, r) in ranges.iter_mut().enumerate() {
        *r = rc(k(left.0 + left.1 - 3 * 44 - 2 * 6 + i as i32 * 50), k(128), k(44), k(24));
    }
    let tabs = [rc(k(150), k(4), k(100), k(23)), rc(k(256), k(4), k(100), k(23))];
    SLay { close: rc(k(f.lw - 3 - 28), k(3), k(24), k(24)), ranges, tabs, title_h: k(30), left, right, down }
}

/// The AI token card (x, y, width, height) and its bar-chart area (x, y, width, height).
pub(crate) fn token_card(k: &dyn Fn(i32) -> i32, l: &SLay) -> ((i32, i32, i32, i32), (i32, i32, i32, i32)) {
    let (x, y, cw, ch) = (k(l.right.0), k(170 + l.down), k(l.right.1), k(84));
    ((x, y, cw, ch), (x + cw / 2 + k(8), y + k(8), cw / 2 - k(20), k(52)))
}

/// x and width of each of the `n` per-day bars inside the chart area.
pub(crate) fn token_bar_slots(k: &dyn Fn(i32) -> i32, l: &SLay, n: usize) -> Vec<(i32, i32)> {
    let (_, (gx, _, gw, _)) = token_card(k, l);
    let nn = n as i32;
    let gap = if nn <= 7 { k(6) } else if nn <= 14 { k(3) } else { k(1) };
    let bw = ((gw - (nn - 1) * gap) / nn).max(1);
    (0..nn).map(|i| (gx + i * (bw + gap), bw)).collect()
}

/// What the mouse is over: 10 = close, 20..=22 = range buttons, 30..=31 = the tabs, 100.. = a token bar
/// (`bars` is how many are drawn, 0 when the card shows none), -1 = nothing.
pub(crate) fn stats_hit(k: &dyn Fn(i32) -> i32, l: &SLay, x: i32, y: i32, bars: usize) -> i32 {
    if bars > 0 {
        let (_, (_, gy, _, gh)) = token_card(k, l);
        if y >= gy && y < gy + gh {
            // the nearest bar within reach, so thin bars close together are told apart
            let near = token_bar_slots(k, l, bars)
                .into_iter()
                .enumerate()
                .filter(|(_, (bx, bw))| x >= bx - k(2) && x < bx + bw + k(2))
                .min_by_key(|(_, (bx, bw))| (2 * x + 1 - (2 * bx + bw)).abs()); // pixel centre to bar centre, doubled
            if let Some((i, _)) = near {
                return 100 + i as i32;
            }
        }
    }
    if contains(&l.close, x, y) {
        return 10;
    }
    for (i, r) in l.tabs.iter().enumerate() {
        if contains(r, x, y) {
            return 30 + i as i32;
        }
    }
    for (i, r) in l.ranges.iter().enumerate() {
        if contains(r, x, y) {
            return 20 + i as i32;
        }
    }
    -1
}

pub(crate) unsafe fn seg_bar(dc: HDC, x: i32, y: i32, w: i32, h: i32, pct: f32, col: u32, gap: i32) {
    let segs = 24i32;
    let sw = (w - (segs - 1) * gap) / segs;
    let on = ((pct.clamp(0.0, 100.0) / 100.0) * segs as f32).round() as i32;
    for i in 0..segs {
        fill(dc, x + i * (sw + gap), y, sw, h, if i < on { col } else { theme().panel_light });
    }
}

/// The window's size in pixels and how the stats fit it.
unsafe fn view(hwnd: HWND) -> (i32, i32, Fit) {
    let mut r = NO_RECT;
    GetWindowRect(hwnd, &mut r);
    let (w, h) = ((r.right - r.left).max(1), (r.bottom - r.top).max(1));
    (w, h, fit(w, h))
}

pub(crate) unsafe fn stats_paint(hwnd: HWND) {
    struct Snap {
        happy: f32,
        energy: f32,
        mood: &'static str,
        today: (u32, u32),
        goal: u32,
        streak: u32,
        best_streak: u32,
        week: (u32, u32),
        range: usize,
        days: Vec<u32>,
        day: u32,
        totals: (u32, u32, u32, Option<(u32, u32)>),
        usage: [u64; 4],
        cache: bool,
        hours: [u32; 24],
        best: Option<u32>,
        rounds: (u32, u32),
        mindful: (u32, u32),
        screen_on: bool,
        apps: Vec<(String, u32)>,
        span: (u32, u32),
        page: u8,
    }
    let sn = {
        let s = ST.lock().unwrap();
        let day = (local_now().0 / 1440) as u32;
        let w = s.stats.week(day);
        Snap {
            cache: s.cache_on,
            happy: s.mood.happy,
            energy: s.mood.energy,
            mood: s.mood.label(),
            today: s.stats.today(day),
            goal: s.stats.goal,
            streak: s.stats.streak(day),
            best_streak: s.stats.best_streak(),
            week: (w.sessions, w.minutes),
            range: s.stats_range,
            days: s.stats.last_n(day, RANGES[s.stats_range].0),
            day,
            totals: s.stats.totals(),
            usage: [s.day_rx, s.day_tx, s.mon_rx, s.mon_tx],
            hours: s.stats.hours,
            best: s.stats.best_hours(),
            rounds: s.stats.finished(day, RANGES[s.stats_range].0),
            mindful: (if s.mindful.0 == day { s.mindful.1 } else { 0 }, s.mindful.2),
            screen_on: s.screen_on,
            apps: s.screen.top(day, 1),
            span: s.screen.total(day, RANGES[s.stats_range].0),
            page: s.stats_page,
        }
    };
    let (w, h, f) = view(hwnd);
    let k = scaler(f.z);
    let lay = slay(&k, f);
    // the left column (focus) and the right one (you and your PC), in pixels
    let (lx, lw) = (k(lay.left.0), k(lay.left.1));
    let (qx, qw) = (k(lay.right.0), k(lay.right.1));
    let ry = |y: i32| k(y + lay.down);
    let hover = STATS_HOVER.load(Relaxed);

    let mut ps: PAINTSTRUCT = zeroed();
    let screen = BeginPaint(hwnd, &mut ps);
    let dc = CreateCompatibleDC(screen);
    let bmp = CreateCompatibleBitmap(screen, w, h);
    let old_bmp = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as i32);

    let b = k(3);
    fill(dc, 0, 0, w, h, theme().accent);
    fill(dc, b, b, w - 2 * b, h - 2 * b, theme().ink);
    fill(dc, b, b, w - 2 * b, lay.title_h - b, theme().accent);

    let mkfont = |px: i32| CreateFontW(-k(px), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3, 49, wide("Consolas").as_ptr());
    let (f14, f12, f26) = (mkfont(14), mkfont(12), mkfont(26));
    let old_font = SelectObject(dc, f14);

    // title bar + close button
    SetTextColor(dc, theme().ink);
    let mut tr = rc(k(14), 0, k(130), lay.title_h);
    text_at(dc, "PIXEL STATS", &mut tr, DT_SINGLELINE | DT_VCENTER);
    SelectObject(dc, f12);
    for (i, (t, name)) in lay.tabs.iter().zip(PAGES).enumerate() {
        let on = sn.page as usize == i;
        let hot = hover == 30 + i as i32;
        fill(dc, t.left, t.top, t.right - t.left, t.bottom - t.top, if on { theme().ink } else if hot { CREAM } else { theme().accent });
        SetTextColor(dc, if on { theme().accent } else { theme().ink });
        let mut r = *t;
        text_at(dc, name, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
    }
    SelectObject(dc, f14);
    let c = &lay.close;
    fill(dc, c.left, c.top, c.right - c.left, c.bottom - c.top, if hover == 10 { CREAM } else { theme().ink });
    let cp = k(2);
    let cross: Vec<&[u8]> = CROSS.to_vec();
    sprite(dc, &cross, c.left + (c.right - c.left - 7 * cp) / 2, c.top + (c.bottom - c.top - 7 * cp) / 2, cp,
        &|ch| (ch == b'X').then_some(if hover == 10 { theme().ink } else { theme().accent }));

    if sn.page == 1 {
        crate::history::draw(dc, &k, &lay, (f14, f12, f26), hover);
    } else {
        // three headline cards
        let gap = k(8);
        let cw = (lw - 2 * gap) / 3;
        let cards = [
            ("TODAY", format!("{}/{}", sn.today.0, sn.goal), format!("{} MIN FOCUSED", sn.today.1), TOMATO),
            ("STREAK", format!("{}D", sn.streak), format!("BEST EVER {}D", sn.best_streak), GREEN),
            ("THIS WEEK", format!("{}", sn.week.0), format!("{}H {:02}M FOCUSED", sn.week.1 / 60, sn.week.1 % 60), UP_BLUE),
        ];
        for (i, (label, value, sub, accent)) in cards.into_iter().enumerate() {
            let x = lx + i as i32 * (cw + gap);
            let y = k(42);
            fill(dc, x, y, cw, k(76), accent);
            fill(dc, x + k(2), y + k(2), cw - k(4), k(72), theme().panel);
            SelectObject(dc, f12);
            SetTextColor(dc, theme().dim);
            let mut r = rc(x + k(10), y + k(6), cw - k(14), k(16));
            text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER);
            SelectObject(dc, f26);
            SetTextColor(dc, accent);
            let mut r = rc(x + k(10), y + k(22), cw - k(14), k(32));
            text_at(dc, &value, &mut r, DT_SINGLELINE | DT_VCENTER);
            SelectObject(dc, f12);
            SetTextColor(dc, theme().hint);
            let mut r = rc(x + k(10), y + k(54), cw - k(14), k(16));
            text_at(dc, &sub, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }

        // mood and energy
        SelectObject(dc, f14);
        for (i, (label, pct, col, val)) in [
            ("MOOD", sn.happy, PINK, sn.mood.to_uppercase()),
            ("ENERGY", sn.energy, UP_BLUE, format!("{:.0}%", sn.energy)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = ry(42) + i as i32 * k(26);
            SetTextColor(dc, CREAM);
            let mut r = rc(qx, y, k(80), k(22));
            text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER);
            seg_bar(dc, qx + k(82), y + k(5), qw - k(82) - k(96), k(12), pct, col, k(2));
            SetTextColor(dc, col);
            let mut r = rc(qx + qw - k(90), y, k(90), k(22));
            text_at(dc, &val, &mut r, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
        }

        // chart header with the range switch
        SetTextColor(dc, theme().accent);
        let mut r = rc(lx, k(128), k(250), k(24));
        text_at(dc, "FOCUS SESSIONS PER DAY", &mut r, DT_SINGLELINE | DT_VCENTER);
        for (i, rect) in lay.ranges.iter().enumerate() {
            let active = i == sn.range;
            let hot = hover == 20 + i as i32;
            fill(dc, rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top, if active { GREEN } else { theme().panel_edge });
            fill(dc, rect.left + k(2), rect.top + k(2), rect.right - rect.left - k(4), rect.bottom - rect.top - k(4),
                if active { theme().ink } else if hot { theme().panel_light } else { theme().panel });
            SetTextColor(dc, if active { GREEN } else { CREAM });
            let mut rr = *rect;
            text_at(dc, RANGES[i].1, &mut rr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
        }

        // the bar chart, with a dashed line at the daily goal
        let (cx0, cy0, cw2, ch2) = (lx, k(158), lw, k(136));
        fill(dc, cx0, cy0, cw2, ch2, theme().panel_edge);
        fill(dc, cx0 + k(2), cy0 + k(2), cw2 - k(4), ch2 - k(4), theme().panel);
        let n = sn.days.len() as i32;
        let pad = k(8);
        let bgap = if n <= 7 { k(12) } else if n <= 14 { k(6) } else { k(2) };
        let bw = ((cw2 - 2 * pad - (n - 1) * bgap) / n).max(2);
        let top_pad = k(18); // room for the value labels
        let plot_h = ch2 - top_pad - k(8);
        let base_y = cy0 + ch2 - k(8);
        let peak = sn.days.iter().copied().max().unwrap_or(0).max(sn.goal).max(1);
        let goal_y = base_y - (plot_h as f32 * sn.goal as f32 / peak as f32).round() as i32;
        let mut dx = cx0 + k(2) + k(4);
        while dx < cx0 + cw2 - k(6) {
            fill(dc, dx, goal_y, k(4), 1.max(k(1)), ALERT_ORANGE);
            dx += k(8);
        }
        SelectObject(dc, f12);
        for (i, v) in sn.days.iter().enumerate() {
            let bx = cx0 + pad + i as i32 * (bw + bgap);
            let bh = (plot_h as f32 * *v as f32 / peak as f32).round() as i32;
            let today = i as i32 == n - 1;
            let col = if today { TOMATO } else if *v >= sn.goal { GREEN } else { UP_BLUE };
            if bh > 0 {
                fill(dc, bx, base_y - bh, bw, bh, col);
                if n <= 14 {
                    SetTextColor(dc, col);
                    let mut r = rc(bx - k(6), base_y - bh - k(15), bw + k(12), k(14));
                    text_at(dc, &v.to_string(), &mut r, DT_SINGLELINE | DT_CENTER);
                }
            } else {
                fill(dc, bx, base_y - 1.max(k(1)), bw, 1.max(k(1)), theme().panel_light);
            }
            // weekday initial under the bar
            let wd = (sn.day + i as u32 + 4 + 7 * 5 - (n as u32 - 1)) % 7;
            SetTextColor(dc, if today { TOMATO } else { theme().dim });
            let mut r = rc(bx - k(3), cy0 + ch2 + k(2), bw + k(6), k(14));
            text_at(dc, ["S", "M", "T", "W", "T", "F", "S"][wd as usize], &mut r, DT_SINGLELINE | DT_CENTER);
        }
        SetTextColor(dc, theme().dim);
        let mut r = rc(lx, cy0 + ch2 + k(18), lw, k(14));
        text_at(dc, &format!("GREEN = GOAL MET ({} PER DAY)   RED = TODAY   DASHED = GOAL", sn.goal), &mut r, DT_SINGLELINE | DT_VCENTER);

        // all-time totals
        let (sessions, minutes, active, best) = sn.totals;
        let best_txt = best.map_or("-".to_string(), |(d, n)| {
            format!("{} ({} SESSIONS)", ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"][((d + 4) % 7) as usize], n)
        });
        let avg = if active > 0 { sessions as f32 / active as f32 } else { 0.0 };
        SelectObject(dc, f14);
        let ty = ry(392);
        for (i, (label, val)) in [
            ("ALL TIME", format!("{} SESSIONS, {}H {:02}M", sessions, minutes / 60, minutes % 60)),
            ("ACTIVE DAYS", format!("{}   ({:.1} SESSIONS EACH)", active, avg)),
            ("BEST DAY", best_txt),
            ("MINDFUL", format!("{} MIN TODAY, {}H {:02}M IN ALL", sn.mindful.0, sn.mindful.1 / 60, sn.mindful.1 % 60)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = ty + i as i32 * k(20);
            SetTextColor(dc, theme().dim);
            let mut r = rc(qx, y, k(120), k(20));
            text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER);
            SetTextColor(dc, CREAM);
            let mut r = rc(qx + k(122), y, qw - k(122), k(20));
            text_at(dc, &val, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }

        // when focus comes easiest, and how many rounds were seen through
        {
            let (x, y, cw, ch) = (lx, k(340), lw, k(100));
            fill(dc, x, y, cw, ch, TOMATO);
            fill(dc, x + k(2), y + k(2), cw - k(4), ch - k(4), theme().panel);
            let (done, stopped) = sn.rounds;
            let begun = done + stopped;
            let half = (cw - k(20)) / 2;
            for (i, (label, value, sub)) in [
                ("BEST TIME TO FOCUS".to_string(), sn.best.map_or("-".to_string(), |h| format!("{h}:00-{}:00", (h + 2) % 24)), "FROM ALL YOUR FINISHED ROUNDS".to_string()),
                (format!("ROUNDS FINISHED  {}", RANGES[sn.range].1), if begun == 0 { "-".to_string() } else { format!("{}%", done * 100 / begun) }, format!("{done} OF {begun}, {stopped} STOPPED EARLY")),
            ]
            .into_iter()
            .enumerate()
            {
                let lx = x + k(10) + i as i32 * (half + k(10));
                SelectObject(dc, f12);
                SetTextColor(dc, theme().dim);
                let mut r = rc(lx, y + k(5), half, k(16));
                text_at(dc, &label, &mut r, DT_SINGLELINE | DT_VCENTER);
                SelectObject(dc, f26);
                SetTextColor(dc, if i == 0 { TOMATO } else { GREEN });
                let mut r = rc(lx, y + k(19), half, k(28));
                text_at(dc, &value, &mut r, DT_SINGLELINE | DT_VCENTER);
                SelectObject(dc, f12);
                SetTextColor(dc, theme().hint);
                let mut r = rc(lx, y + k(46), half, k(14));
                text_at(dc, &sub, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            }
            // the minutes in each hour of the day, the best two in red
            let (gx, gy, gw, gh) = (x + k(10), y + k(64), cw - k(20), k(18));
            let bgap = k(2);
            let bw = ((gw - 23 * bgap) / 24).max(1);
            let peak = sn.hours.iter().copied().max().unwrap_or(0).max(1);
            for (hour, m) in sn.hours.iter().enumerate() {
                let bx = gx + hour as i32 * (bw + bgap);
                let best = sn.best.is_some_and(|b| hour as u32 == b || hour as u32 == (b + 1) % 24);
                let bh = (gh as f32 * *m as f32 / peak as f32).round() as i32;
                if bh > 0 {
                    fill(dc, bx, gy + gh - bh, bw, bh, if best { TOMATO } else { UP_BLUE });
                } else {
                    fill(dc, bx, gy + gh - 1.max(k(1)), bw, 1.max(k(1)), theme().panel_light);
                }
                if hour % 6 == 0 {
                    SetTextColor(dc, theme().dim);
                    let mut r = rc(bx - k(6), gy + gh + k(1), bw + k(12), k(13));
                    text_at(dc, &hour.to_string(), &mut r, DT_SINGLELINE | DT_CENTER);
                }
            }
        }

        // data usage
        let uw = (qw - gap) / 2;
        for (i, (label, rx, tx)) in [("DATA TODAY", sn.usage[0], sn.usage[1]), ("DATA THIS MONTH", sn.usage[2], sn.usage[3])]
            .into_iter()
            .enumerate()
        {
            let x = qx + i as i32 * (uw + gap);
            let y = ry(100);
            fill(dc, x, y, uw, k(60), UP_BLUE);
            fill(dc, x + k(2), y + k(2), uw - k(4), k(56), theme().panel);
            SelectObject(dc, f12);
            SetTextColor(dc, theme().dim);
            let mut r = rc(x + k(10), y + k(5), uw - k(14), k(16));
            text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER);
            SelectObject(dc, f14);
            SetTextColor(dc, GREEN);
            let mut r = rc(x + k(10), y + k(21), uw - k(14), k(18));
            text_at(dc, &format!("DOWN  {}", format_bytes(rx)), &mut r, DT_SINGLELINE | DT_VCENTER);
            SetTextColor(dc, UP_BLUE);
            let mut r = rc(x + k(10), y + k(38), uw - k(14), k(18));
            text_at(dc, &format!("UP    {}", format_bytes(tx)), &mut r, DT_SINGLELINE | DT_VCENTER);
        }

        // AI token usage for the selected period (Claude Code, Codex, OpenCode)
        {
            let tv = TOK.lock().unwrap().clone();
            let n = RANGES[sn.range].0 as usize;
            let ((x, y, cwid, chei), (_gx, gy, _gw, gh)) = token_card(&k, &lay);
            fill(dc, x, y, cwid, chei, PINK);
            fill(dc, x + k(2), y + k(2), cwid - k(4), chei - k(4), theme().panel);
            SelectObject(dc, f12);
            SetTextColor(dc, theme().dim);
            let mut r = rc(x + k(10), y + k(5), cwid / 2, k(16));
            text_at(dc, &format!("AI TOKENS  {}", RANGES[sn.range].1), &mut r, DT_SINGLELINE | DT_VCENTER);
            if !tv.found {
                SelectObject(dc, f26);
                SetTextColor(dc, PINK);
                let mut r = rc(x + k(10), y + k(20), cwid / 2, k(30));
                text_at(dc, "-", &mut r, DT_SINGLELINE | DT_VCENTER);
                SelectObject(dc, f12);
                SetTextColor(dc, theme().hint);
                let mut r = rc(x + k(10), y + k(54), cwid - k(20), k(16));
                // the Stats window shows the tokens whether or not the bubble does
                let why = if crate::tokens::LOOKED.load(Relaxed) { "NO CLAUDE CODE, CODEX OR OPENCODE LOGS FOUND" } else { "LOOKING FOR CLAUDE CODE, CODEX AND OPENCODE LOGS..." };
                text_at(dc, why, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            } else {
                let total = tv.sum(n);
                let days = tv.per_day(n, sn.cache);
                let avg = days.iter().sum::<u64>() / n as u64;
                // average per day, top right of the left half
                SetTextColor(dc, theme().hint);
                let mut r = rc(x + k(10), y + k(5), cwid / 2 - k(14), k(16));
                text_at(dc, &format!("AVG {}/DAY", fmt_tokens(avg)), &mut r, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
                SelectObject(dc, f26);
                SetTextColor(dc, PINK);
                let mut r = rc(x + k(10), y + k(20), cwid / 2, k(30));
                text_at(dc, &fmt_tokens(shown(&total, sn.cache)), &mut r, DT_SINGLELINE | DT_VCENTER);
                SelectObject(dc, f12);
                SetTextColor(dc, theme().hint);
                let mut line1 = format!("OUT {}  IN {}", fmt_tokens(total.output), fmt_tokens(total.input));
                if sn.cache {
                    line1.push_str(&format!("  CACHE {}", fmt_tokens(total.cache_read)));
                }
                let mut r = rc(x + k(10), y + k(51), cwid / 2 - k(6), k(14));
                text_at(dc, &line1, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
                let split: Vec<String> = (0..3)
                    .filter_map(|i| {
                        let v = shown(&tv.sum_src(i, n), sn.cache);
                        (v > 0).then(|| format!("{} {}", SOURCES[i], fmt_tokens(v)))
                    })
                    .collect();
                SetTextColor(dc, theme().dim);
                let mut r = rc(x + k(10), y + k(65), cwid - k(20), k(14));
                text_at(dc, &split.join("  "), &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
                // per-day bars for the period, today in red
                let peak = days.iter().copied().max().unwrap_or(0).max(1);
                let nn = days.len() as i32;
                let slots = token_bar_slots(&k, &lay, days.len());
                let hot_bar = if hover >= 100 { Some((hover - 100) as usize) } else { None };
                for (i, v) in days.iter().enumerate() {
                    let (bx, bw) = slots[i];
                    let bh = ((gh as f32 * *v as f32 / peak as f32).round() as i32).max(k(1));
                    let col = if Some(i) == hot_bar { CREAM } else if i as i32 == nn - 1 { TOMATO } else if *v > 0 { UP_BLUE } else { theme().panel_light };
                    fill(dc, bx, gy + gh - bh, bw, bh, col);
                }
                // tooltip for the hovered bar: that day's exact numbers
                if let Some(i) = hot_bar.filter(|i| *i < days.len()) {
                    let di = DAYS - days.len() + i;
                    let mut dsum = Counts::default();
                    for s in 0..3 {
                        let c = tv.src[s][di];
                        dsum.input += c.input;
                        dsum.output += c.output;
                        dsum.cache_write += c.cache_write;
                        dsum.cache_read += c.cache_read;
                    }
                    let day = sn.day as i64 - (days.len() as i64 - 1 - i as i64);
                    let mut lines = vec![
                        tokens::day_label(day),
                        format!("{} TOKENS", fmt_tokens(days[i])),
                        format!("OUT {}  IN {}", fmt_tokens(dsum.output), fmt_tokens(dsum.input)),
                    ];
                    if sn.cache {
                        lines.push(format!("CACHE READS {}", fmt_tokens(dsum.cache_read)));
                    }
                    let (tw, lh) = (k(158), k(16));
                    let th = lines.len() as i32 * lh + k(12);
                    let (bx, bw) = slots[i];
                    let tx = (bx + bw / 2 - tw / 2).clamp(k(6), w - tw - k(6));
                    let ty = y - th - k(6);
                    fill(dc, tx, ty, tw, th, PINK);
                    fill(dc, tx + k(2), ty + k(2), tw - k(4), th - k(4), theme().ink);
                    for (li, l) in lines.iter().enumerate() {
                        SetTextColor(dc, if li == 0 { PINK } else if li == 1 { CREAM } else { theme().hint });
                        let mut r = rc(tx + k(8), ty + k(6) + li as i32 * lh, tw - k(12), lh);
                        text_at(dc, l, &mut r, DT_SINGLELINE | DT_VCENTER);
                    }
                }
            }
        }

        // screen time: the programs in front today, and the average over the chosen days
        {
            let (x, y, cw, ch) = (qx, ry(264), qw, k(114));
            fill(dc, x, y, cw, ch, GREEN);
            fill(dc, x + k(2), y + k(2), cw - k(4), ch - k(4), theme().panel);
            let lw = cw / 3;
            let today: u32 = sn.apps.iter().map(|a| a.1).sum();
            SelectObject(dc, f12);
            SetTextColor(dc, theme().dim);
            let mut r = rc(x + k(10), y + k(5), lw, k(16));
            text_at(dc, "SCREEN TIME TODAY", &mut r, DT_SINGLELINE | DT_VCENTER);
            SelectObject(dc, f26);
            SetTextColor(dc, GREEN);
            let big = if !sn.screen_on { "OFF".to_string() } else if today == 0 { "-".to_string() } else { screentime::clock(today) };
            let mut r = rc(x + k(10), y + k(22), lw, k(30));
            text_at(dc, &big, &mut r, DT_SINGLELINE | DT_VCENTER);
            SelectObject(dc, f12);
            SetTextColor(dc, theme().hint);
            let (secs, days) = sn.span;
            let lines = if !sn.screen_on {
                ["TURN ON IN SETTINGS,".to_string(), "SHOW, SCREEN TIME".to_string()]
            } else {
                [format!("AVG {}/DAY {}", screentime::clock(secs / days.max(1)), RANGES[sn.range].1), format!("{days} DAYS USED")]
            };
            for (i, l) in lines.iter().enumerate() {
                let mut r = rc(x + k(10), y + k(56) + i as i32 * k(16), lw - k(4), k(14));
                text_at(dc, l, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            }
            // the busiest programs, one bar each
            let (rx, rw, row) = (x + lw + k(8), cw - lw - k(18), k(20));
            let peak = sn.apps.first().map_or(1, |a| a.1.max(1));
            if sn.screen_on && sn.apps.is_empty() {
                SetTextColor(dc, theme().hint);
                let mut r = rc(rx, y + k(8), rw, row);
                text_at(dc, "NOTHING COUNTED YET TODAY", &mut r, DT_SINGLELINE | DT_VCENTER);
            }
            for (i, (exe, s)) in sn.apps.iter().take(screentime::TOP).enumerate() {
                let ry = y + k(8) + i as i32 * row;
                SetTextColor(dc, CREAM);
                let mut r = rc(rx, ry, k(104), row);
                text_at(dc, &screentime::name(exe).to_uppercase(), &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
                let (bx, bw) = (rx + k(110), rw - k(110) - k(66));
                fill(dc, bx, ry + k(6), bw, k(8), theme().panel_light);
                fill(dc, bx, ry + k(6), ((bw as f32 * *s as f32 / peak as f32).round() as i32).max(k(2)), k(8), if i == 0 { GREEN } else { UP_BLUE });
                SetTextColor(dc, theme().hint);
                let mut r = rc(rx + rw - k(62), ry, k(62), row);
                text_at(dc, &screentime::clock(*s), &mut r, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
            }
        }
    }

    BitBlt(screen, 0, 0, w, h, dc, 0, 0, SRCCOPY);
    SelectObject(dc, old_font);
    DeleteObject(f14);
    DeleteObject(f12);
    DeleteObject(f26);
    SelectObject(dc, old_bmp);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(hwnd, &ps);
}

const WM_MOUSELEAVE: u32 = 0x02A3; // not exported by the windows-sys features we use

/// How many token bars the card is currently drawing (0 when it shows none).
fn bar_count() -> usize {
    let range = ST.lock().unwrap().stats_range;
    if TOK.lock().unwrap().found { RANGES[range].0 as usize } else { 0 }
}

/// What the mouse is over on the page that is showing.
fn hit_now(k: &dyn Fn(i32) -> i32, l: &SLay, x: i32, y: i32) -> i32 {
    if ST.lock().unwrap().stats_page == 1 {
        // the title bar is the same; the rest is the history page
        let h = stats_hit(k, l, x, y, 0);
        if matches!(h, 10 | 30 | 31) {
            return h;
        }
        let today = (unsafe { local_now() }.0 / 1440) as u32;
        return crate::history::hit(k, l, x, y, today);
    }
    stats_hit(k, l, x, y, bar_count())
}

/// Which edge or corner of a `w` x `h` window the point is on, as a Windows hit-test code
/// (HTLEFT..=HTBOTTOMRIGHT), or 0 when it is inside. `grip` is how thick the edge is.
#[cfg_attr(not(windows), allow(dead_code))] // resizing by the edges is Windows only for now
pub(crate) fn edge_at(x: i32, y: i32, w: i32, h: i32, grip: i32) -> isize {
    let (l, r, t, b) = (x < grip, x >= w - grip, y < grip, y >= h - grip);
    match (l, r, t, b) {
        (true, _, true, _) => 13, // HTTOPLEFT
        (_, true, true, _) => 14, // HTTOPRIGHT
        (true, _, _, true) => 16, // HTBOTTOMLEFT
        (_, true, _, true) => 17, // HTBOTTOMRIGHT
        (true, ..) => 10,         // HTLEFT
        (_, true, ..) => 11,      // HTRIGHT
        (_, _, true, _) => 12,    // HTTOP
        (.., true) => 15,         // HTBOTTOM
        _ => 0,
    }
}

pub(crate) unsafe extern "system" fn stats_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (mx, my) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
    match msg {
        WM_PAINT => {
            stats_paint(hwnd);
            0
        }
        WM_DPICHANGED => {
            // the drawing follows the window's size, so taking Windows' new size is enough
            resize_for_dpi(hwnd, lp);
            0
        }
        #[cfg(windows)]
        WM_SIZE => {
            InvalidateRect(hwnd, null(), 0);
            0
        }
        #[cfg(windows)]
        WM_GETMINMAXINFO => {
            let d = win_scale(hwnd);
            let mm = &mut *(lp as *mut MINMAXINFO);
            mm.ptMinTrackSize = POINT { x: (MIN_W as f32 * d) as i32, y: (MIN_H as f32 * d) as i32 };
            0
        }
        #[cfg(windows)]
        WM_EXITSIZEMOVE => {
            // remember the size, at 100% scale, for the next time it opens
            let (w, h, _) = view(hwnd);
            let d = win_scale(hwnd);
            let mut s = ST.lock().unwrap();
            let size = ((w as f32 / d).round() as i32, (h as f32 / d).round() as i32);
            if s.stats_size != size {
                s.stats_size = size;
                save_cfg(&s);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            if IsWindowVisible(hwnd) != 0 {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_NCHITTEST => {
            let mut p = POINT { x: (lp & 0xFFFF) as i16 as i32, y: ((lp >> 16) & 0xFFFF) as i16 as i32 };
            ScreenToClient(hwnd, &mut p);
            let (w, h, f) = view(hwnd);
            let k = scaler(f.z);
            let lay = slay(&k, f);
            #[cfg(windows)]
            {
                let edge = edge_at(p.x, p.y, w, h, (6.0 * win_scale(hwnd)) as i32);
                if edge != 0 {
                    return edge; // drag an edge or corner to resize
                }
            }
            let _ = (w, h);
            if drags(&lay, p.x, p.y) {
                2 // HTCAPTION: drag by the title bar
            } else {
                1 // HTCLIENT
            }
        }
        WM_MOUSEMOVE => {
            let (_, _, f) = view(hwnd);
            let k = scaler(f.z);
            let h = hit_now(&k, &slay(&k, f), mx, my);
            // ask Windows to tell us when the mouse leaves, so the tooltip does not stick
            let mut tme = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            TrackMouseEvent(&mut tme);
            if STATS_HOVER.swap(h, Relaxed) != h {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            if STATS_HOVER.swap(-1, Relaxed) != -1 {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (_, _, f) = view(hwnd);
            let k = scaler(f.z);
            match hit_now(&k, &slay(&k, f), mx, my) {
                10 => {
                    ShowWindow(hwnd, SW_HIDE);
                }
                h @ 30..=31 => {
                    ST.lock().unwrap().stats_page = (h - 30) as u8;
                    STATS_HOVER.store(-1, Relaxed);
                    InvalidateRect(hwnd, null(), 0);
                }
                h @ 20..=22 => {
                    ST.lock().unwrap().stats_range = (h - 20) as usize;
                    InvalidateRect(hwnd, null(), 0);
                }
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// The window's size in pixels for a `lw` x `lh` size at 100%, shrunk (keeping its shape)
/// to fit a `sw` x `sh` work area.
pub(crate) fn open_size(lw: i32, lh: i32, dpi: f32, sw: i32, sh: i32) -> (i32, i32) {
    let (w, h) = (lw as f32 * dpi, lh as f32 * dpi);
    let shrink = 1f32.min((sw as f32 - 16.0).max(1.0) / w).min((sh as f32 - 16.0).max(1.0) / h);
    ((w * shrink).round() as i32, (h * shrink).round() as i32)
}

pub(crate) unsafe fn show_stats() {
    let mut w = hw(&STATS_WND);
    if w.is_null() {
        let wa = primary_work();
        let dpi = scales(MonitorFromPoint(POINT { x: wa.left, y: wa.top }, MONITOR_DEFAULTTOPRIMARY)).0;
        // two columns the first time, then the size it was last left at; never bigger than the screen
        let (lw, lh) = match ST.lock().unwrap().stats_size {
            (w, h) if w >= MIN_W && h >= MIN_H => (w, h),
            _ => (STATS_W, STATS_H),
        };
        let (ww, wh) = open_size(lw, lh, dpi, wa.right - wa.left, wa.bottom - wa.top);
        w = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            wide("PixelStatsWnd").as_ptr(),
            wide("Pixel Pet - Stats").as_ptr(),
            WS_POPUP,
            wa.left + (wa.right - wa.left - ww) / 2,
            wa.top + (wa.bottom - wa.top - wh).max(0) / 2,
            ww,
            wh,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        STATS_WND.store(w as isize, Relaxed);
        SetTimer(w, 1, 1000, None); // keep mood and data usage fresh while it is open
    }
    InvalidateRect(w, null(), 0);
    ShowWindow(w, SW_SHOW);
    SetForegroundWindow(w);
}

#[cfg(test)]
mod hit_tests {
    use super::*;

    /// Window sizes in pixels: the two layouts at a few scales, and some odd shapes.
    fn sizes() -> Vec<(i32, i32)> {
        let mut v = Vec::new();
        for d in [0.75f32, 1.0, 1.25, 1.5, 2.0] {
            for (w, h) in [(STATS_W, STATS_H), (TALL_W, TALL_H), (MIN_W, MIN_H), (1400, 500), (600, 1200), (2000, 2000)] {
                v.push(((w as f32 * d) as i32, (h as f32 * d) as i32));
            }
        }
        v
    }

    #[test]
    fn the_tabs_and_the_close_button_can_be_clicked_and_the_rest_of_the_title_bar_drags() {
        for (w, h) in sizes() {
            let f = fit(w, h);
            let k = scaler(f.z);
            let l = slay(&k, f);
            for (i, t) in l.tabs.iter().enumerate() {
                let (x, y) = ((t.left + t.right) / 2, (t.top + t.bottom) / 2);
                assert!(!drags(&l, x, y), "tab {i} at {w}x{h} would drag instead of being clicked");
                assert_eq!(stats_hit(&k, &l, x, y, 0), 30 + i as i32);
                assert!(t.right < l.close.left, "tab {i} at {w}x{h} runs into the close button");
            }
            let c = &l.close;
            assert!(!drags(&l, (c.left + c.right) / 2, (c.top + c.bottom) / 2));
            assert!(drags(&l, k(60), k(15)), "the title itself still drags the window");
            assert!(!drags(&l, k(60), l.title_h + k(5)), "below the title bar nothing drags");
        }
    }

    #[test]
    fn hovering_a_token_bar_gives_its_index_and_empty_space_gives_none() {
        for (w, h) in sizes() {
            let f = fit(w, h);
            let k = scaler(f.z);
            let l = slay(&k, f);
            for n in [7usize, 14, 30] {
                let slots = token_bar_slots(&k, &l, n);
                assert_eq!(slots.len(), n);
                let (_, (_, gy, _, gh)) = token_card(&k, &l);
                for (i, (bx, bw)) in slots.iter().enumerate() {
                    assert_eq!(stats_hit(&k, &l, bx + bw / 2, gy + gh / 2, n), 100 + i as i32, "bar {i} of {n} at {w}x{h}");
                }
                // above the chart, and with no bars drawn, nothing is hit
                assert_eq!(stats_hit(&k, &l, slots[0].0, gy - k(20), n), -1);
                assert_eq!(stats_hit(&k, &l, slots[0].0, gy + gh / 2, 0), -1);
            }
        }
    }

    #[test]
    fn bars_stay_inside_the_card() {
        for (w, h) in sizes() {
            let f = fit(w, h);
            let k = scaler(f.z);
            let l = slay(&k, f);
            let ((cx, _, cw, _), _) = token_card(&k, &l);
            for n in [7usize, 14, 30] {
                let s = token_bar_slots(&k, &l, n);
                let (lx, lw) = s[n - 1];
                assert!(s[0].0 >= cx && lx + lw <= cx + cw);
            }
        }
    }

    #[test]
    fn everything_fits_inside_the_window_whatever_its_size() {
        // the bug this guards: drawn for one size, shown in another after a monitor move
        for (w, h) in sizes() {
            let f = fit(w, h);
            let k = scaler(f.z);
            let l = slay(&k, f);
            let tall = if f.wide { STATS_H } else { TALL_H };
            assert!(k(tall) <= h + 1, "{w}x{h}: content {} tall", k(tall));
            assert!(l.close.right <= w && l.close.left >= 0, "{w}x{h}: close button outside");
            assert!(l.ranges[2].right <= k(l.left.0 + l.left.1) + 1, "{w}x{h}: range buttons outside the column");
            assert!(k(l.right.0 + l.right.1) <= w, "{w}x{h}: right column outside");
            let ((cx, cy, cw, ch), _) = token_card(&k, &l);
            assert!(cx + cw <= w && cy + ch <= h + 1, "{w}x{h}: token card outside");
        }
    }

    #[test]
    fn two_columns_at_first_and_a_narrow_window_turns_to_one() {
        assert!(fit(STATS_W, STATS_H).wide);
        assert!(!fit(TALL_W, TALL_H).wide);
        assert!(!fit(500, 1000).wide);
        assert!(fit(1600, 700).wide);
        // at its usual size the two columns sit exactly where they always have
        let f = fit(STATS_W, STATS_H);
        let l = slay(&scaler(f.z), f);
        assert_eq!((l.left, l.right, l.down), ((14, 452), (480, 452), 0));
        // stretching it wider keeps the text the same size and gives the columns the room
        let (a, b) = (fit(STATS_W, STATS_H), fit(STATS_W + 300, STATS_H));
        assert_eq!(a.z, b.z);
        assert!(b.lw > a.lw);
    }

    #[test]
    fn edges_and_corners_resize_and_the_middle_does_not() {
        assert_eq!(edge_at(2, 2, 400, 300, 6), 13);
        assert_eq!(edge_at(398, 298, 400, 300, 6), 17);
        assert_eq!(edge_at(398, 150, 400, 300, 6), 11);
        assert_eq!(edge_at(200, 298, 400, 300, 6), 15);
        assert_eq!(edge_at(200, 150, 400, 300, 6), 0);
    }

    #[test]
    fn it_opens_no_bigger_than_the_screen_and_keeps_its_shape() {
        assert_eq!(open_size(STATS_W, STATS_H, 1.0, 1920, 1040), (STATS_W, STATS_H));
        let (w, h) = open_size(STATS_W, STATS_H, 2.0, 1280, 700);
        assert!(w <= 1280 && h <= 700);
        assert!(((w as f32 / h as f32) - STATS_W as f32 / STATS_H as f32).abs() < 0.02);
    }
}
