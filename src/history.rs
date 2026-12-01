//! The second page of the Stats window: a focus heatmap of the last thirteen weeks, this week
//! against the last one, when your days start and end, and your records.

use crate::prelude::*;
use crate::stats::{day_of, DayTimes, Records};
use crate::statswin::SLay;

/// Weeks the heatmap shows (the focus history keeps ninety days).
pub(crate) const WEEKS: u32 = 13;
/// Days in the start-and-end chart.
pub(crate) const SPAN_DAYS: u32 = 14;
/// What the mouse can be over on this page: a square of the heatmap.
pub(crate) const CELL_HIT: i32 = 200;

/// The four cards: (x, y, width, height): the heatmap, your day, this week against last, records.
/// In two columns they make a square of four; in one they stack.
pub(crate) fn cards(k: &dyn Fn(i32) -> i32, l: &SLay) -> [(i32, i32, i32, i32); 4] {
    let ((lx, lw), (rx, rw)) = (l.left, l.right);
    if l.down == 0 {
        let (top, h1, h2) = (42, 236, 200);
        let y2 = top + h1 + 10;
        [(lx, top, lw, h1), (rx, top, rw, h1), (lx, y2, lw, h2), (rx, y2, rw, h2)].map(|(x, y, w, h)| (k(x), k(y), k(w), k(h)))
    } else {
        let mut y = 42;
        [236, 190, 190, 190].map(|h| {
            let c = (k(lx), k(y), k(lw), k(h));
            y += h + 8;
            c
        })
    }
}

/// A square of the heatmap: column (week, oldest first), row (Monday first).
pub(crate) fn cell_rect(k: &dyn Fn(i32) -> i32, l: &SLay, col: u32, row: u32) -> RECT {
    let (x, y, _, _) = cards(k, l)[0];
    // whole offsets scaled at once, so rounding does not add up across thirteen weeks
    let step = 22 + 4;
    let (gx, gy) = (x + k(36), y + k(30));
    rc(gx + k(col as i32 * step), gy + k(row as i32 * step), k(22), k(22))
}

/// Days since 1970 of the Monday that starts the heatmap's first week, for `today`.
pub(crate) fn first_monday(today: u32) -> u32 {
    let monday = today - (today + 3) % 7; // 1970-01-01 was a Thursday
    monday.saturating_sub((WEEKS - 1) * 7)
}

/// Which square the mouse is over: CELL_HIT + days after the first Monday, or -1.
pub(crate) fn hit(k: &dyn Fn(i32) -> i32, l: &SLay, x: i32, y: i32, today: u32) -> i32 {
    let first = first_monday(today);
    for col in 0..WEEKS {
        for row in 0..7 {
            let d = first + col * 7 + row;
            if d <= today && contains(&cell_rect(k, l, col, row), x, y) {
                return CELL_HIT + (col * 7 + row) as i32;
            }
        }
    }
    -1
}

/// How dark a day's square is, 0 (nothing) to 4, by minutes focused.
pub(crate) fn level(minutes: u32) -> usize {
    match minutes {
        0 => 0,
        1..=25 => 1,
        26..=75 => 2,
        76..=150 => 3,
        _ => 4,
    }
}

/// "4H 05M", or "25M" under an hour.
pub(crate) fn hm(m: u32) -> String {
    if m >= 60 { format!("{}H {:02}M", m / 60, m % 60) } else { format!("{m}M") }
}

/// A time of day from a minute of the day (past midnight it goes on: 1500 is 1:00).
pub(crate) fn clock(m: u32) -> String {
    let m = m % 1440;
    format!("{}:{:02}", m / 60, m % 60)
}

/// This week against last week: the change in words and whether it is good news.
pub(crate) fn change(now: u32, before: u32, more_is_better: Option<bool>) -> (String, Option<bool>) {
    if before == 0 {
        return (if now == 0 { "-".into() } else { "NEW".into() }, more_is_better.map(|_| now > 0).filter(|_| now > 0));
    }
    let pct = (now as i64 - before as i64) * 100 / before as i64;
    let text = match pct {
        0 => "SAME".to_string(),
        p if p > 0 => format!("+{p}%"),
        p => format!("{p}%"),
    };
    (text, more_is_better.filter(|_| pct != 0).map(|m| (pct > 0) == m))
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |c: u32, s: u32| ((c >> s) & 0xff) as f32;
    let one = |s: u32| ((ch(a, s) + (ch(b, s) - ch(a, s)) * t).round() as u32) << s;
    one(0) | one(8) | one(16)
}

struct Snap {
    day: u32,           // today, as the focus history counts days
    minutes: Vec<u32>,  // focus minutes from the first Monday to today
    week: (u32, u32, u32),
    last_week: (u32, u32, u32),
    screen: (u32, u32),
    times: DayTimes,
    last_times: DayTimes,
    today_span: Option<(u32, u32)>,
    spans: Vec<Option<(u32, u32)>>,
    records: Records,
    screen_on: bool,
}

pub(crate) unsafe fn draw(dc: HDC, k: &dyn Fn(i32) -> i32, l: &SLay, fonts: (HFONT, HFONT, HFONT), hover: i32) {
    let (f14, f12, f26) = fonts;
    let sn = {
        let s = ST.lock().unwrap();
        let now = local_now().0;
        let day = (now / 1440) as u32;
        let life_day = day_of(now).0;
        let first = first_monday(day);
        let wk = |end: u32| {
            let w = s.stats.week(end);
            (w.minutes, w.sessions, w.active_days)
        };
        Snap {
            day,
            minutes: s.stats.minutes_n(day, day - first + 1),
            week: wk(day),
            last_week: wk(day.saturating_sub(7)),
            screen: (s.screen.total(day, 7).0, s.screen.total(day.saturating_sub(7), 7).0),
            times: s.stats.day_times(life_day, 7),
            last_times: s.stats.day_times(life_day.saturating_sub(7), 7),
            today_span: s.stats.span(life_day),
            spans: (0..SPAN_DAYS).map(|i| s.stats.span(life_day + i + 1 - SPAN_DAYS)).collect(),
            records: s.stats.records(),
            screen_on: s.screen_on,
        }
    };
    let card = |(x, y, w, h): (i32, i32, i32, i32), edge: u32, title: &str| {
        fill(dc, x, y, w, h, edge);
        fill(dc, x + k(2), y + k(2), w - k(4), h - k(4), theme().panel);
        SelectObject(dc, f12);
        SetTextColor(dc, theme().dim);
        let mut r = rc(x + k(10), y + k(6), w - k(20), k(16));
        text_at(dc, title, &mut r, DT_SINGLELINE | DT_VCENTER);
    };
    let [heat, days, weeks, best] = cards(k, l);

    // ---- the heatmap
    card(heat, GREEN, &format!("FOCUS, LAST {WEEKS} WEEKS"));
    let shades = [theme().panel_light, mix(theme().panel, GREEN, 0.35), mix(theme().panel, GREEN, 0.6), mix(theme().panel, GREEN, 0.8), GREEN];
    let first = first_monday(sn.day);
    SelectObject(dc, f12);
    for (row, name) in ["M", "", "W", "", "F", "", "S"].iter().enumerate() {
        let c = cell_rect(k, l, 0, row as u32);
        SetTextColor(dc, theme().dim);
        let mut r = rc(heat.0 + k(12), c.top, k(20), c.bottom - c.top);
        text_at(dc, name, &mut r, DT_SINGLELINE | DT_VCENTER);
    }
    for (i, m) in sn.minutes.iter().enumerate() {
        let (col, row) = (i as u32 / 7, i as u32 % 7);
        let c = cell_rect(k, l, col, row);
        let today = first + i as u32 == sn.day;
        if today || hover == CELL_HIT + i as i32 {
            fill(dc, c.left - k(2), c.top - k(2), c.right - c.left + k(4), c.bottom - c.top + k(4), if today { TOMATO } else { CREAM });
        }
        fill(dc, c.left, c.top, c.right - c.left, c.bottom - c.top, shades[level(*m)]);
    }
    // the key, on the right
    let (kx, ky) = (heat.0 + heat.2 - k(70), heat.1 + k(34));
    SetTextColor(dc, theme().hint);
    let mut r = rc(kx, ky, k(60), k(14));
    text_at(dc, "LESS", &mut r, DT_SINGLELINE);
    for (i, c) in shades.iter().enumerate() {
        fill(dc, kx + k(4), ky + k(20) + i as i32 * k(18), k(14), k(14), *c);
    }
    let mut r = rc(kx, ky + k(20) + 5 * k(18), k(60), k(14));
    text_at(dc, "MORE", &mut r, DT_SINGLELINE);
    let focused = sn.minutes.iter().filter(|m| **m > 0).count();
    let mut r = rc(heat.0 + k(36), heat.1 + heat.3 - k(22), heat.2 - k(110), k(16));
    text_at(dc, &format!("{focused} DAYS WITH FOCUS  RED = TODAY"), &mut r, DT_SINGLELINE | DT_VCENTER);

    // ---- your day: when it started and ended
    card(days, UP_BLUE, "YOUR DAY");
    let numbers = [
        ("STARTED TODAY", sn.today_span.map_or("-".into(), |(a, _)| clock(a))),
        ("USUALLY STARTS", sn.times.start.map_or("-".into(), clock)),
        ("USUALLY ENDS", sn.times.end.map_or("-".into(), clock)),
        ("PAST MIDNIGHT", format!("{} OF 7", sn.times.late)),
    ];
    for (i, (label, value)) in numbers.iter().enumerate() {
        let (cw, x) = ((days.2 - k(20)) / 4, days.0 + k(10) + i as i32 * (days.2 - k(20)) / 4);
        SelectObject(dc, f12);
        SetTextColor(dc, theme().dim);
        let mut r = rc(x, days.1 + k(24), cw, k(14));
        text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        SelectObject(dc, f26);
        SetTextColor(dc, if i == 3 && sn.times.late > 0 { ALERT_ORANGE } else { UP_BLUE });
        let mut r = rc(x, days.1 + k(38), cw, k(30));
        text_at(dc, value, &mut r, DT_SINGLELINE | DT_VCENTER);
    }
    // one bar a day from its first to its last moment, 6:00 at the top to 4:00 at night at the bottom
    let (gx, gy, gw, gh) = (days.0 + k(40), days.1 + k(80), days.2 - k(54), days.3 - k(104));
    fill(dc, gx, gy, gw, gh, theme().ink);
    let (from, to) = (6 * 60u32, 1440 + 4 * 60u32);
    let y_of = |m: u32| gy + ((m.clamp(from, to) - from) as f32 / (to - from) as f32 * gh as f32).round() as i32;
    SelectObject(dc, f12);
    for (h, label) in [(6 * 60, "6"), (12 * 60, "12"), (18 * 60, "18"), (24 * 60, "24")] {
        let y = y_of(h);
        fill(dc, gx, y, gw, 1.max(k(1)), theme().panel_edge);
        SetTextColor(dc, theme().dim);
        let mut r = rc(days.0 + k(10), y - k(7), k(26), k(14));
        text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
    }
    let n = sn.spans.len() as i32;
    let slot = gw / n;
    for (i, s) in sn.spans.iter().enumerate() {
        let Some((a, b)) = s else { continue };
        let today = i as i32 == n - 1;
        let (top, bottom) = (y_of(*a), y_of(*b).max(y_of(*a) + k(3)));
        fill(dc, gx + i as i32 * slot + slot / 4, top, (slot / 2).max(k(3)), bottom - top, if today { TOMATO } else if *b >= 1440 { ALERT_ORANGE } else { UP_BLUE });
    }
    SetTextColor(dc, theme().hint);
    let mut r = rc(days.0 + k(10), days.1 + days.3 - k(22), days.2 - k(20), k(16));
    text_at(dc, &format!("LAST {SPAN_DAYS} DAYS  ORANGE = PAST MIDNIGHT  A DAY RUNS TO 4:00"), &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);

    // ---- this week against last week
    card(weeks, PINK, "THIS WEEK  VS  LAST WEEK");
    let late_change = (sn.times.late, sn.last_times.late);
    let rows: Vec<(&str, String, String, (String, Option<bool>))> = vec![
        ("FOCUS TIME", hm(sn.week.0), hm(sn.last_week.0), change(sn.week.0, sn.last_week.0, Some(true))),
        ("ROUNDS", sn.week.1.to_string(), sn.last_week.1.to_string(), change(sn.week.1, sn.last_week.1, Some(true))),
        ("DAYS WITH FOCUS", sn.week.2.to_string(), sn.last_week.2.to_string(), change(sn.week.2, sn.last_week.2, Some(true))),
        (
            "SCREEN TIME",
            if sn.screen_on { hm(sn.screen.0 / 60) } else { "OFF".into() },
            if sn.screen_on { hm(sn.screen.1 / 60) } else { "-".into() },
            if sn.screen_on { change(sn.screen.0 / 60, sn.screen.1 / 60, None) } else { ("-".into(), None) },
        ),
        ("PAST MIDNIGHT", format!("{} DAYS", late_change.0), format!("{} DAYS", late_change.1), change(late_change.0, late_change.1, Some(false))),
    ];
    let cols = [weeks.0 + k(10), weeks.0 + k(180), weeks.0 + k(280), weeks.0 + k(374)];
    SelectObject(dc, f12);
    SetTextColor(dc, theme().dim);
    for (c, head) in [(1, "THIS"), (2, "LAST"), (3, "CHANGE")] {
        let mut r = rc(cols[c], weeks.1 + k(26), k(90), k(14));
        text_at(dc, head, &mut r, DT_SINGLELINE | DT_VCENTER);
    }
    SelectObject(dc, f14);
    for (i, (label, now, before, (ch, good))) in rows.iter().enumerate() {
        let y = weeks.1 + k(44) + i as i32 * k(26);
        if i > 0 {
            fill(dc, weeks.0 + k(10), y - k(3), weeks.2 - k(20), 1.max(k(1)), theme().panel_light);
        }
        for (c, text, col) in [(0, *label, theme().dim), (1, now.as_str(), CREAM), (2, before.as_str(), theme().hint)] {
            SetTextColor(dc, col);
            let mut r = rc(cols[c], y, if c == 0 { k(166) } else { k(92) }, k(22));
            text_at(dc, text, &mut r, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
        SetTextColor(dc, match good {
            Some(true) => GREEN,
            Some(false) => TOMATO,
            None => theme().hint,
        });
        let mut r = rc(cols[3], y, k(70), k(22));
        text_at(dc, ch, &mut r, DT_SINGLELINE | DT_VCENTER);
    }

    // ---- records
    card(best, ALERT_ORANGE, "PERSONAL RECORDS");
    let r = sn.records;
    let lines = [
        ("LONGEST STREAK", if r.streak == 1 { "1 DAY".to_string() } else { format!("{} DAYS", r.streak) }),
        ("MOST ROUNDS IN A DAY", r.rounds.to_string()),
        ("LONGEST FOCUS DAY", hm(r.day_minutes)),
        ("BEST 7 DAYS IN A ROW", hm(r.week_minutes)),
    ];
    for (i, (label, value)) in lines.iter().enumerate() {
        let y = best.1 + k(30) + i as i32 * k(36);
        SelectObject(dc, f14);
        SetTextColor(dc, theme().dim);
        let mut rr = rc(best.0 + k(10), y, k(220), k(30));
        text_at(dc, label, &mut rr, DT_SINGLELINE | DT_VCENTER);
        SelectObject(dc, f26);
        SetTextColor(dc, ALERT_ORANGE);
        let mut rr = rc(best.0 + k(230), y, best.2 - k(240), k(30));
        text_at(dc, if r == Records::default() { "-" } else { value }, &mut rr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
    }

    // ---- the hovered square: its day and minutes
    if hover >= CELL_HIT {
        let i = (hover - CELL_HIT) as u32;
        if let Some(m) = sn.minutes.get(i as usize) {
            let c = cell_rect(k, l, i / 7, i % 7);
            let lines = [crate::tokens::day_label((first + i) as i64), if *m == 0 { "NO FOCUS".to_string() } else { format!("{} FOCUSED", hm(*m)) }];
            let (tw, lh) = (k(150), k(16));
            let th = 2 * lh + k(12);
            let tx = (c.left + (c.right - c.left) / 2 - tw / 2).max(k(6));
            let ty = c.top - th - k(6);
            fill(dc, tx, ty, tw, th, GREEN);
            fill(dc, tx + k(2), ty + k(2), tw - k(4), th - k(4), theme().ink);
            SelectObject(dc, f12);
            for (li, l) in lines.iter().enumerate() {
                SetTextColor(dc, if li == 0 { GREEN } else { CREAM });
                let mut r = rc(tx + k(8), ty + k(6) + li as i32 * lh, tw - k(12), lh);
                text_at(dc, l, &mut r, DT_SINGLELINE | DT_VCENTER);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::statswin::{fit, scaler, slay, STATS_H, STATS_W, TALL_H, TALL_W};

    #[test]
    fn the_heatmap_starts_on_a_monday_and_ends_with_today() {
        for today in 20_000..20_007u32 {
            let first = first_monday(today);
            assert_eq!((first + 3) % 7, 0, "a Monday");
            let days = today - first + 1;
            assert!(days > (WEEKS - 1) * 7 && days <= WEEKS * 7, "{days}");
        }
    }

    #[test]
    fn every_square_can_be_hovered_and_nothing_after_today() {
        let f = fit(STATS_W, STATS_H);
        let (k, l) = (scaler(f.z), slay(&scaler(f.z), f));
        let today = 20_003; // a Sunday... or not: whatever it is, its square is the last one
        let first = first_monday(today);
        for i in 0..=(today - first) {
            let c = cell_rect(&k, &l, i / 7, i % 7);
            assert_eq!(hit(&k, &l, c.left + 2, c.top + 2, today), CELL_HIT + i as i32);
        }
        let after = today - first + 1;
        if after % 7 != 0 {
            let c = cell_rect(&k, &l, after / 7, after % 7);
            assert_eq!(hit(&k, &l, c.left + 2, c.top + 2, today), -1);
        }
    }

    #[test]
    fn the_cards_fit_the_window_and_the_grid_fits_its_card() {
        // both shapes, a few scales, and windows stretched wider or taller
        for d in [0.75f32, 1.0, 1.5, 2.0] {
            for (w, h) in [(STATS_W, STATS_H), (TALL_W, TALL_H), (1400, 500), (600, 1200), (2000, 2000)] {
                let (w, h) = ((w as f32 * d) as i32, (h as f32 * d) as i32);
                let f = fit(w, h);
                let k = scaler(f.z);
                let l = slay(&k, f);
                let all = cards(&k, &l);
                for (i, (x, y, cw, ch)) in all.iter().copied().enumerate() {
                    assert!(x >= 0 && y >= l.title_h && x + cw <= w && y + ch <= h, "card {i} at {w}x{h}");
                    for (j, o) in all.iter().enumerate().skip(i + 1) {
                        let apart = x + cw <= o.0 || o.0 + o.2 <= x || y + ch <= o.1 || o.1 + o.3 <= y;
                        assert!(apart, "cards {i} and {j} overlap at {w}x{h}");
                    }
                }
                let (x, y, cw, ch) = all[0];
                let last = cell_rect(&k, &l, WEEKS - 1, 6);
                assert!(last.right <= x + cw - k(74) && last.bottom <= y + ch - k(24), "the grid leaves room for the key and the note at {w}x{h}");
            }
        }
    }

    #[test]
    fn changes_read_as_good_or_bad_news() {
        assert_eq!(change(120, 100, Some(true)), ("+20%".into(), Some(true)));
        assert_eq!(change(80, 100, Some(true)), ("-20%".into(), Some(false)));
        assert_eq!(change(3, 1, Some(false)), ("+200%".into(), Some(false)), "more late nights is not good news");
        assert_eq!(change(5, 5, Some(true)), ("SAME".into(), None));
        assert_eq!(change(50, 0, Some(true)), ("NEW".into(), Some(true)));
        assert_eq!(change(0, 0, Some(true)), ("-".into(), None));
        assert_eq!(change(90, 60, None), ("+50%".into(), None), "screen time is neither");
        assert_eq!(level(0), 0);
        assert_eq!(level(25), 1);
        assert_eq!(level(200), 4);
        assert_eq!((hm(45), hm(245), clock(1440 + 75)), ("45M".into(), "4H 05M".into(), "1:15".into()));
    }
}
