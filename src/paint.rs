//! Painting the pet window: pet, bubbles, focus cards and the pixel hub menu.

use crate::prelude::*;

/// The picture the pet is drawn on before it is shown, kept between paints.
struct Easel {
    dc: HDC,
    bmp: HBITMAP,
    dots: *mut u32,
    size: (i32, i32),
    font: HFONT,
    font_px: i32,
}

thread_local! {
    static EASEL: std::cell::RefCell<Easel> = const {
        std::cell::RefCell::new(Easel { dc: null_mut(), bmp: null_mut(), dots: null_mut(), size: (0, 0), font: null_mut(), font_px: 0 })
    };
}

/// A drawing surface of this size with the pet's font selected, or None if Windows is out of them.
unsafe fn easel(screen: HDC, w: i32, h: i32, font_px: i32) -> Option<(HDC, *mut u32, HFONT)> {
    EASEL.with(|e| {
        let mut e = e.borrow_mut();
        if e.dc.is_null() {
            e.dc = CreateCompatibleDC(screen);
            SetBkMode(e.dc, TRANSPARENT as i32);
        }
        if e.size != (w, h) {
            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h; // top row first
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut dots: *mut std::ffi::c_void = null_mut();
            let bmp = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &mut dots, null_mut(), 0);
            if bmp.is_null() || dots.is_null() {
                return None;
            }
            SelectObject(e.dc, bmp);
            if !e.bmp.is_null() {
                DeleteObject(e.bmp);
            }
            (e.bmp, e.dots, e.size) = (bmp, dots as *mut u32, (w, h));
        }
        if e.font_px != font_px {
            let font = CreateFontW(-font_px, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3 /* NONANTIALIASED */, 49, wide("Consolas").as_ptr());
            SelectObject(e.dc, font);
            if !e.font.is_null() {
                DeleteObject(e.font);
            }
            (e.font, e.font_px) = (font, font_px);
        }
        Some((e.dc, e.dots, e.font))
    })
}

/// The part of a staircase, ramp or ladder that falls inside the window.
unsafe fn draw_way(dc: HDC, a: (i32, i32), b: (i32, i32), way: Way, ramp: bool, px: i32, w: i32, h: i32) {
    let (wood, edge) = (rgb(0xd9, 0xa5, 0x6b), rgb(0x9c, 0x6b, 0x3f));
    let (low, high) = if a.1 > b.1 { (a, b) } else { (b, a) };
    if way == Way::Ladder {
        let (half, rail) = (5 * px, px);
        let (top, bottom) = ((high.1 - 2 * px).max(-px), low.1.min(h + px));
        if bottom <= top {
            return;
        }
        for x in [a.0 - half, a.0 + half - rail] {
            fill(dc, x - 1, top, rail + 2, bottom - top, PET_INK);
            fill(dc, x, top, rail, bottom - top, edge);
        }
        // rungs stay put while the pet climbs past them
        let gap = 4 * px;
        let mut y = low.1 - gap;
        while y > top {
            if y < bottom {
                fill(dc, a.0 - half + rail, y - 1, 2 * half - 2 * rail, px + 2, PET_INK);
                fill(dc, a.0 - half + rail, y, 2 * half - 2 * rail, px, wood);
            }
            y -= gap;
        }
        return;
    }
    let dir = if high.0 > low.0 { 1 } else { -1 };
    let (rise, run) = (3 * px, 3 * px);
    let n = ((low.1 - high.1) / rise.max(1)).max(1);
    for i in 0..=n {
        // the tread the feet stand on at this height
        let y = low.1 - i * rise;
        let x = low.0 + dir * i * run;
        if x < -4 * run || x > w + 4 * run || y < -2 * rise || y > h + 2 * rise {
            continue;
        }
        let left = if dir > 0 { x } else { x - run };
        if ramp {
            for k in 0..3 {
                let (kx, ky) = (left + k * px, if dir > 0 { y - k * px } else { y - (2 - k) * px });
                fill(dc, kx, ky, px, 2 * px, if i % 4 == 0 { edge } else { wood });
                fill(dc, kx, ky + 2 * px, px, 1.max(px / 3), PET_INK);
            }
        } else {
            fill(dc, left - 1, y - 1, run + px + 2, px + 2, PET_INK);
            fill(dc, left, y, run + px, px, wood);
            fill(dc, left + px, y + px + 1, run - px, rise - px, edge);
        }
    }
}

/// Wrap `text` to width `w` in the selected font, keeping at most `lines` lines: longer text is
/// shortened and ends in "...". Returns the text to draw and its height.
unsafe fn fit_lines(dc: HDC, text: &str, w: i32, lines: i32) -> (String, i32) {
    let height = |t: &str, flags: u32| {
        let mut m = RECT { left: 0, top: 0, right: w.max(1), bottom: 0 };
        text_at(dc, t, &mut m, flags | DT_CALCRECT);
        m.bottom - m.top
    };
    let wrapped = |t: &str| height(t, DT_WORDBREAK | DT_EDITCONTROL);
    let most = height("Ag", DT_SINGLELINE).max(1) * lines;
    let h = wrapped(text);
    if h <= most {
        return (text.to_string(), h);
    }
    // the longest start of the text that still fits once "..." is added
    let chars: Vec<char> = text.chars().collect();
    let cut = |n: usize| chars[..n].iter().collect::<String>().trim_end().to_string() + "...";
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if wrapped(&cut(mid)) <= most { lo = mid } else { hi = mid - 1 }
    }
    let t = cut(lo);
    let h = wrapped(&t).min(most);
    (t, h)
}

pub(crate) unsafe fn paint(hwnd: HWND) {
    let (scale, tick, speed, up, (show_speed, show_up), bits, fact, alert, pet, pose) = {
        let s = ST.lock().unwrap();
        let alert = s.alert.and_then(|id| s.todos.iter().find(|t| t.id == id)).map(|t| t.text.clone());
        let asks = alert.is_none() && s.question && !s.menu && !s.focus;
        let alert = if asks { Some("May I look once a day whether there is a newer Pixel Pet?".to_string()) } else { alert };
        let fact = if alert.is_some() {
            None
        } else if s.msg_left > 0 {
            Some(s.msg.clone())
        } else if s.fact_left > 0 && !s.focus {
            Some(fact_text(s.fact))
        } else {
            None
        };
        (eff_scale(&s), s.tick, s.speed, s.up, (s.show_speed, s.show_up), s.bits, fact, alert, &PETS[s.pet], s.mood.act())
    };
    struct FocusSnap {
        focus: bool,
        tasks: Vec<(u32, String, Option<i64>)>,
        phase: u8,
        remain: u64,
        total: u64,
        running: bool,
        done: u32,
        goal: u32,
        calm: bool, // a running round in the calm style: only a small time bubble
        game: bool,
        breath: Option<(f32, u64, u64)>, // a breathing session: seconds in, seconds left, length
    }
    let fs = {
        let s = ST.lock().unwrap();
        // top-level tasks only, each with its subtask count; an open subtask whose task is
        // already finished is listed on its own so it is not lost
        let parent_done = |p: u32| s.todos.iter().any(|q| q.id == p && q.done);
        let open: Vec<&Todo> = s.todos.iter().filter(|t| !t.done && t.parent.map_or(true, parent_done)).collect();
        FocusSnap {
            focus: s.focus,
            tasks: open
                .iter()
                .map(|t| {
                    let text = match todo::progress(&s.todos, t.id) {
                        Some((d, n)) => format!("{}  [{d}/{n}]", t.text),
                        None => t.text.clone(),
                    };
                    (t.id, text, t.due)
                })
                .collect(),
            phase: s.pomo_phase,
            remain: pomo_remaining(&s),
            total: pomo_len(&s),
            running: s.pomo_running,
            done: s.stats.today((local_now().0 / 1440) as u32).0,
            goal: s.stats.goal,
            calm: presence::calm_round(&s),
            game: s.game_on,
            breath: s.breathe.map(|(began, secs)| {
                let t = began.elapsed().as_secs_f32();
                (t, (secs as u64).saturating_sub(t as u64), secs as u64)
            }),
        }
    };
    let (minimal, hover, pc, pet_size) = {
        let s = ST.lock().unwrap();
        (s.minimal, s.hover, s.show_pc.then_some((s.cpu, s.ram)), pet_scale(&s))
    };
    let ms = hub_view();
    let fact = if ms.open { None } else { fact }; // the hub has the stage
    let u = |v: i32| (v as f32 * scale).round() as i32;
    // the pet: what its body is doing, and the little things flying around it
    let (g, clip, t, posed, facing, parts, meal, hungry_for, resting, trail, hat, carrying) = {
        let s = ST.lock().unwrap();
        let b = &s.body;
        let clip = b.clip(pose);
        (geo(&s), clip, b.t, body::posed(b, pet, clip), b.facing, b.parts.clone(), b.meal, b.food, b.mode == Mode::Rest, b.trail.clone(), body::hat(&s), b.carrying)
    };
    let scarf = seasons::scarf(ST.lock().unwrap().look);
    let (w, h) = (g.w, g.h);
    let (flipx, flipy) = g.flip;

    let mut ps: PAINTSTRUCT = zeroed();
    let screen = BeginPaint(hwnd, &mut ps);
    let Some((dc, dots, font)) = easel(screen, w, h, u(13)) else {
        EndPaint(hwnd, &ps);
        return;
    };
    fill(dc, 0, 0, w, h, KEY);

    // --- pet ---
    let px = g.px;
    let (cw, ch) = (g.cw, g.ch);
    let (cx, base_y) = g.origin();
    let cy = base_y;
    let (feet_x, feet_y) = g.feet();
    let mut rig = posed;
    rig.hat = hat;
    rig.scarf = scarf;
    if carrying {
        rig.prop = Prop::Ball;
    }
    let mut wr: RECT = zeroed();
    GetWindowRect(hwnd, &mut wr);
    if matches!(clip, Clip::Stand | Clip::Tired) && resting {
        // eyes follow the mouse while the pet is awake
        let mut cp: POINT = zeroed();
        GetCursorPos(&mut cp);
        let dx = cp.x - (wr.left + feet_x);
        rig.look = (if dx > u(90) { 1.0 } else if dx < -u(90) { -1.0 } else { 0.0 }) * facing as f32;
    }
    for (a, b, way) in &trail {
        let a = (a.0 as i32 - wr.left, a.1 as i32 - wr.top);
        let b = (b.0 as i32 - wr.left, b.1 as i32 - wr.top);
        draw_way(dc, a, b, *way, pet.build == Build::Wheels, px, w, h);
    }
    // minimal mode in a focus round: a ring of dots on the floor fills up as the round goes on, so
    // the time can be seen at a glance without hovering. The back half lies behind the pet.
    let ring = (minimal && fs.focus && fs.breath.is_none() && !ms.open && fs.total > 0).then(|| {
        let accent = if !fs.running { theme().dim } else if fs.phase == 0 { TOMATO } else { GREEN };
        let done = fs.total.saturating_sub(fs.remain) as f32 / fs.total as f32;
        focus_ring(cw, ap_for(minimal, pet_size), done, accent, &u)
    });
    if let Some(r) = &ring {
        for (dx, dy, c, back) in r {
            if *back {
                fill(dc, feet_x + dx, feet_y + dy, ap_for(minimal, pet_size), ap_for(minimal, pet_size), *c);
            }
        }
    }
    let mut art = Surface { px: std::slice::from_raw_parts_mut(dots, (w * h) as usize), w, h };
    GdiFlush();
    let body_art = compose(pet, &rig);
    if rig.clones > 0.05 {
        for side in [-1.0f32, 1.0] {
            let ghost = Rig { alpha: 0.5 * rig.clones, ..rig };
            let at = (feet_x as f32 + side * 9.0 * rig.clones * px as f32, feet_y as f32);
            blit(&mut art, &body_art, pet, &ghost, at, px as f32, facing);
        }
    }
    blit(&mut art, &body_art, pet, &rig, (feet_x as f32, feet_y as f32), px as f32, facing);

    let ap = ap_for(minimal, pet_size);
    for (dx, dy, c, back) in ring.iter().flatten() {
        if !*back {
            fill(dc, feet_x + dx, feet_y + dy, ap, ap, *c);
        }
    }
    if clip == Clip::Dizzy {
        // stars circling the head
        let (hx, hy) = (feet_x as f32, (feet_y - ch) as f32 - 1.5 * ap as f32);
        for k in 0..3 {
            let a = t * 5.0 + k as f32 * 2.094;
            let (sx, sy) = (hx + a.cos() * cw as f32 * 0.5, hy + a.sin() * 2.5 * ap as f32);
            sprite(dc, &SPARK, sx as i32 - ap, sy as i32 - ap, ap, &|c| (c == b'X').then_some(rgb(0xff, 0xe0, 0x66)));
        }
    }
    if clip == Clip::Hungry {
        // a thought bubble with what it would like
        let food = FOODS[hungry_for].grid;
        let (fw, fh) = (food[0].len() as i32 * ap, food.len() as i32 * ap);
        let (bw, bh) = (fw + 6 * ap, fh + 6 * ap);
        let bx = (feet_x - bw / 2).clamp(0, w - bw);
        let by = if flipy { feet_y + 3 * ap } else { (feet_y - ch - bh - 5 * ap).max(0) };
        for (x, y, w, h) in [(bx + ap, by, bw - 2 * ap, bh), (bx, by + ap, bw, bh - 2 * ap)] {
            fill(dc, x, y, w, h, CREAM);
        }
        if !flipy {
            fill(dc, feet_x - ap, by + bh + ap, 2 * ap, 2 * ap, CREAM);
        }
        sprite(dc, food, bx + 3 * ap, by + 3 * ap, ap, &pet_color);
    }
    if let Some(m) = meal.filter(|m| !m.out) {
        let food = FOODS[m.food].grid;
        let fp = (px * 2 / 3).max(2);
        let (fw, fh) = (food[0].len() as i32 * fp, food.len() as i32 * fp);
        sprite(dc, food, m.x as i32 - wr.left - fw / 2, m.y as i32 - wr.top - fh, fp, &pet_color);
    }
    for q in &parts {
        let (x, y) = (q.x as i32 - wr.left, q.y as i32 - wr.top);
        let k = q.age / q.life;
        let one = |rows: &[&[u8]], p: i32| sprite(dc, rows, x - rows[0].len() as i32 * p / 2, y - rows.len() as i32 * p / 2, p, &|c| (c == b'X').then_some(q.c));
        match q.bit {
            Bit::Heart => one(&HEART, ap),
            Bit::Spark => one(&SPARK, if k < 0.6 { ap } else { (ap * 2 / 3).max(1) }),
            Bit::Drop => one(&DROP, ap),
            Bit::Note => one(&NOTE, ap),
            Bit::Alarm => one(&ALARM, ap),
            Bit::Zed => one(&ZED, if k < 0.35 { (ap * 2 / 3).max(1) } else { ap }),
            Bit::Burst => one(&BURST, (ap as f32 * (1.0 + k)) as i32),
            Bit::Crumb => fill(dc, x, y, ap, ap, q.c),
            Bit::Cell => one(&CELL, ap),
            Bit::Flake | Bit::Leaf | Bit::Petal => {
                // they sway as they fall
                let x = x + ((q.age * 2.4 + q.life * 9.0).sin() * 2.0 * ap as f32) as i32;
                match q.bit {
                    Bit::Flake => {
                        fill(dc, x - ap / 2, y - ap * 3 / 2, ap, 3 * ap, q.c);
                        fill(dc, x - ap * 3 / 2, y - ap / 2, 3 * ap, ap, q.c);
                    }
                    Bit::Leaf => {
                        let tip = if (q.age * 2.4 + q.life * 9.0).cos() > 0.0 { 0 } else { ap };
                        fill(dc, x - ap, y - ap, 2 * ap, ap, q.c);
                        fill(dc, x - tip, y, ap, ap, q.c);
                    }
                    _ => fill(dc, x - ap, y - ap / 2, 2 * ap, ap, q.c),
                }
            }
            Bit::Firefly => {
                if (q.age * 4.0) as i32 % 3 != 2 {
                    fill(dc, x - ap / 2, y - ap / 2, ap, ap, q.c);
                }
            }
            Bit::Dust => {
                let d = ((2.4 * (1.0 - k)) * ap as f32) as i32 + 1;
                fill(dc, x - d / 2, y - d, d, d, q.c);
            }
            Bit::Smoke => {
                let d = ((1.4 + 2.4 * k) * ap as f32) as i32;
                if k < 0.75 || (tick + x as u32) % 2 == 0 {
                    fill(dc, x - d / 2, y - d / 2, d, d, q.c);
                }
            }
        }
    }
    let pet_rect = RECT { left: cx - px, top: cy - px, right: cx + cw + px, bottom: cy + ch };
    let mut hover_rect = pet_rect; // grows with whatever is drawn beside the pet

    // --- info bubble beside the pet; hidden in focus mode, while it is moving about or has food
    // out beside it (the food lands on that side), and until hovered in minimal mode ---
    if !fs.focus && fs.breath.is_none() && !ms.open && resting && !meal.is_some_and(|m| !m.out) && (!minimal || hover) {
    let ap = u(3);
    let (row_h, bd, frame) = if minimal { (u(26), u(1).max(1), theme().panel_edge) } else { (u(26), u(3), GREEN) };
    let ai_tokens = { let (on, cache) = { let s = ST.lock().unwrap(); (s.tokens_on, s.cache_on) }; let t = TOK.lock().unwrap(); let n = shown(&t.sum(1), cache); (on && t.found && n > 0).then(|| n) };
    let now = if ST.lock().unwrap().show_now { media::NOW.lock().unwrap().clone() } else { None };
    let nrows = show_speed as i32 + show_up as i32 + pc.is_some() as i32 + now.is_some() as i32 + ai_tokens.is_some() as i32;
    if nrows > 0 {
    let (bw, bh) = (u(142), row_h * nrows + 2 * bd);
    let bx = if flipx { cx + cw + u(22) } else { cx - bw - u(22) };
    let by = if flipy { u(10) } else { h - bh - u(10) };
    fill(dc, bx, by, bw, bh, frame);
    hover_rect = presence::union(hover_rect, rc(bx, by, bw, bh));
    fill(dc, bx + bd, by + bd, bw - 2 * bd, bh - 2 * bd, theme().ink);
    let mut lines: Vec<(f64, u32, bool)> = Vec::new();
    if show_speed {
        lines.push((speed, GREEN, true));
    }
    if show_up {
        lines.push((up, UP_BLUE, false));
    }
    for (n, (bps, col, down)) in lines.into_iter().enumerate() {
        let ry = by + bd + row_h * n as i32;
        let arrow: Vec<&[u8]> = if down { ARROW.to_vec() } else { ARROW.iter().rev().copied().collect() };
        sprite(dc, &arrow, bx + bd + u(10), ry + (row_h - 7 * ap) / 2, ap, &|c| (c == b'X').then_some(col));
        SetTextColor(dc, col);
        let txt = wide(&format_rate(bps, bits));
        let mut tr = RECT { left: bx + bd + u(40), top: ry, right: bx + bw - bd, bottom: ry + row_h };
        DrawTextW(dc, txt.as_ptr(), -1, &mut tr, DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    }
    if let Some((cpu, ram)) = pc {
        let ry = by + bd + row_h * (show_speed as i32 + show_up as i32);
        SetTextColor(dc, theme().hint);
        let mut lr = rc(bx + bd + u(8), ry, bw, row_h);
        text_at(dc, &format!("CPU {cpu}%"), &mut lr, DT_SINGLELINE | DT_VCENTER);
        let mut rr = RECT { left: bx, top: ry, right: bx + bw - bd - u(4), bottom: ry + row_h };
        text_at(dc, &format!("RAM {ram}%"), &mut rr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
    }
    if let Some(n) = now {
        let ry = by + bd + row_h * (show_speed as i32 + show_up as i32 + pc.is_some() as i32);
        sprite(dc, &NOTE, bx + bd + u(8), ry + (row_h - u(12)) / 2, u(2), &|c| (c == b'X').then_some(if n.playing { GREEN } else { theme().dim }));
        SetTextColor(dc, CREAM);
        let mut tr = RECT { left: bx + bd + u(24), top: ry, right: bx + bw - bd - u(4), bottom: ry + row_h };
        text_at(dc, &media::line(&n), &mut tr, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
    }
    if let Some(t) = ai_tokens {
        let ry = by + bd + row_h * (nrows - 1);
        SetTextColor(dc, PINK);
        let mut lr = RECT { left: bx + bd + u(8), top: ry, right: bx + bd + u(40), bottom: ry + row_h };
        DrawTextW(dc, wide("AI").as_ptr(), -1, &mut lr, DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
        let txt = wide(&format!("{} TOK", fmt_tokens(t)));
        let mut tr = RECT { left: bx + bd + u(40), top: ry, right: bx + bw - bd, bottom: ry + row_h };
        DrawTextW(dc, txt.as_ptr(), -1, &mut tr, DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    }
    }
    }

    // --- focus mode: pomodoro timer card + open tasks card, stacked next to the pet ---
    let mut frects: Vec<(RECT, FAct)> = Vec::new();
    let (pad, bdr, sh) = (u(10), u(3), u(4));
    let ox = if flipx { w - u(PANEL_W) } else { 0 }; // the panels leave the pet its margin
    let (fx, fw) = (ox + u(2), u(PANEL_W) - u(2) - sh - u(2));
    let measure = |dc: HDC, t: &[u16]| -> i32 {
        let mut m = RECT { left: 0, top: 0, right: fw - 2 * (pad + bdr), bottom: 0 };
        DrawTextW(dc, t.as_ptr(), -1, &mut m, DT_WORDBREAK | DT_CALCRECT | DT_NOPREFIX);
        m.bottom
    };
    // what the speech bubble will be (shown text, text height, total height), if there is one
    let alert_shown = alert.as_ref().map(|text| {
        let mut shown: String = text.chars().take(90).collect();
        if shown.len() < text.len() {
            shown.push_str("...");
        }
        shown
    });
    let (alert_head_h, alert_btn_h, alert_gap) = (u(18), u(24), u(8));
    let bubble_h = if let Some(shown) = &alert_shown {
        2 * (bdr + pad) + alert_head_h + measure(dc, &wide(shown)) + alert_gap + alert_btn_h
    } else if let Some(f) = &fact {
        measure(dc, &wide(f)) + 2 * (pad + bdr)
    } else {
        0
    };
    // in focus mode the bubble takes the tasks card's slot (never covers the timer)
    let mut focus_bubble_y: Option<i32> = None;
    // minimal mode folds the cards into a small clock until hovered; a bubble keeps them folded
    // so its buttons do not jump away from the mouse
    // breathing: a small bubble says when to breathe in, hold and breathe out
    if let Some((t, left, total)) = fs.breath.filter(|_| !ms.open) {
        let (_, phase) = breath(t);
        let label = ["BREATHE IN", "HOLD", "BREATHE OUT"][phase as usize];
        let accent = [UP_BLUE, PINK, GREEN][phase as usize];
        let x = side_bubble(dc, label, accent, (total - left, total), flipx, (cx, cw, cy), &u);
        hover_rect = presence::union(hover_rect, x);
    }
    let cards = fs.focus && !ms.open && ((!minimal && !fs.calm) || (hover && bubble_h == 0));
    if fs.focus && fs.breath.is_none() && !ms.open && !cards && fs.calm {
        // a small speech bubble beside its head: minutes only, seconds in the last one
        let accent = if fs.phase == 0 { TOMATO } else { GREEN };
        let text = if fs.remain >= 60 { format!("{} MIN", fs.remain.div_ceil(60)) } else { format!("{}S", fs.remain) };
        let label = if fs.phase == 0 { text } else { format!("BREAK {text}") };
        let r = side_bubble(dc, &label, accent, (fs.total.saturating_sub(fs.remain), fs.total), flipx, (cx, cw, cy), &u);
        hover_rect = presence::union(hover_rect, r);
    } else if fs.focus && !ms.open && !cards {
        let (pw, ph) = (u(58), u(24));
        let x = if flipx { cx + cw + u(8) } else { cx - u(8) - pw };
        let y = cy + (ch - ph) / 2;
        let b = u(1).max(1);
        fill(dc, x, y, pw, ph, theme().panel_edge);
        fill(dc, x + b, y + b, pw - 2 * b, ph - 2 * b, theme().ink);
        SetTextColor(dc, if !fs.running { theme().dim } else if fs.phase == 0 { TOMATO } else { GREEN });
        let mut r = rc(x, y, pw, ph);
        text_at(dc, &format!("{:02}:{:02}", fs.remain / 60, fs.remain % 60), &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
        hover_rect = presence::union(hover_rect, rc(x, y, pw, ph));
    }
    if cards {
        let (fpad, fb) = (u(8), u(3));
        let (x0, pw) = (ox + u(2), u(PANEL_W) - u(2) - u(6));
        let gap = u(8);
        let tc_h = u(118);
        // Task rows wrap to two lines. They share the space five one-line rows used to have
        // (the height rules.rs checks fits the window); tasks that do not fit go to "+N more".
        let (iw, bs) = (pw - 2 * (fb + fpad), u(16));
        let due_w = |due: &Option<i64>| if due.is_some() { u(118) } else { 0 };
        let budget = 5 * u(26);
        let mut rows: Vec<(String, i32, i32)> = Vec::new(); // (text shown, text height, row height)
        let mut used = 0;
        for (_, text, due) in &fs.tasks {
            let (shown, th) = fit_lines(dc, text, iw - bs - u(8) - due_w(due), 2);
            let rh = (th + u(8)).max(u(26));
            if used + rh > budget {
                break;
            }
            used += rh;
            rows.push((shown, th, rh));
        }
        let more = fs.tasks.len() - rows.len();
        let body = if rows.is_empty() { u(26) } else { used };
        let tk_h = 2 * (fb + fpad) + u(22) + body + if more > 0 { u(18) } else { 0 };
        let geom = rules::focus_geom(base_y, ch, flipy, u(12), tc_h, tk_h, bubble_h, gap);
        let (tc_y, tk_y) = (geom.timer_y, geom.tasks_y);
        if bubble_h > 0 {
            focus_bubble_y = Some(geom.bubble_y);
        }
        let ix = x0 + fb + fpad;
        let accent = if fs.phase == 0 { TOMATO } else { GREEN };

        hover_rect = presence::union(hover_rect, rc(x0, tc_y, pw, tc_h));
        if bubble_h == 0 {
            hover_rect = presence::union(hover_rect, rc(x0, tk_y, pw, tk_h));
        }

        // timer card
        fill(dc, x0, tc_y, pw, tc_h, accent);
        fill(dc, x0 + fb, tc_y + fb, pw - 2 * fb, tc_h - 2 * fb, theme().ink);
        let y0 = tc_y + fb + fpad;
        let name = ["FOCUS", "SHORT BREAK", "LONG BREAK"][fs.phase as usize];
        SetTextColor(dc, accent);
        let mut r = RECT { left: ix, top: y0, right: ix + iw, bottom: y0 + u(16) };
        text_at(dc, name, &mut r, DT_SINGLELINE);
        SetTextColor(dc, theme().hint);
        let mut r = RECT { left: ix, top: y0, right: ix + iw, bottom: y0 + u(16) };
        text_at(dc, &format!("{}/{} TODAY", fs.done, fs.goal), &mut r, DT_SINGLELINE | DT_RIGHT);
        // in a break, a game: between the name and the count
        if fs.phase != 0 && fs.game {
            let (cx, cw) = (ix + u(104), u(8) + 4 * u(7));
            let r = RECT { left: cx, top: y0 - u(1), right: cx + cw, bottom: y0 + u(15) };
            fill(dc, r.left, r.top, cw, r.bottom - r.top, accent);
            SetTextColor(dc, theme().ink);
            let small = CreateFontW(-u(11), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3, 49, wide("Consolas").as_ptr());
            let old = SelectObject(dc, small);
            let mut tr = r;
            text_at(dc, "PLAY", &mut tr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
            SelectObject(dc, old);
            DeleteObject(small);
            frects.push((r, FAct::Play));
        }
        let big = CreateFontW(-u(30), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 3, 49, wide("Consolas").as_ptr());
        SelectObject(dc, big);
        SetTextColor(dc, CREAM);
        let mut r = RECT { left: ix, top: y0 + u(16), right: ix + iw, bottom: y0 + u(52) };
        text_at(dc, &format!("{:02}:{:02}", fs.remain / 60, fs.remain % 60), &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
        SelectObject(dc, font);
        DeleteObject(big);
        let (segs, sg) = (20i32, u(2));
        let sw = (iw - (segs - 1) * sg) / segs;
        let filled = if fs.total == 0 { 0 } else { (fs.total.saturating_sub(fs.remain) * segs as u64 / fs.total) as i32 };
        for i in 0..segs {
            fill(dc, ix + i * (sw + sg), y0 + u(56), sw, u(10), if i < filled { accent } else { theme().panel_light });
        }
        let (by, bh, g) = (y0 + u(70), u(24), u(6));
        let bw = (iw - 3 * g) / 4;
        let buttons = [
            (if fs.running { "PAUSE" } else { "START" }, FAct::Toggle, BTN_GREEN),
            ("RESET", FAct::Reset, theme().panel_light),
            ("SKIP", FAct::Skip, theme().panel_light),
            ("EXIT", FAct::Exit, BTN_RED),
        ];
        for (i, (label, act, bg)) in buttons.into_iter().enumerate() {
            let bx = ix + i as i32 * (bw + g);
            fill(dc, bx, by, bw, bh, theme().panel_edge);
            fill(dc, bx + u(2), by + u(2), bw - u(4), bh - u(4), bg);
            SetTextColor(dc, CREAM);
            let mut rr = RECT { left: bx, top: by, right: bx + bw, bottom: by + bh };
            text_at(dc, label, &mut rr, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
            frects.push((RECT { left: bx, top: by, right: bx + bw, bottom: by + bh }, act));
        }

        // tasks card (hidden while the pet is talking: the bubble uses its slot)
        if bubble_h == 0 {
        fill(dc, x0, tk_y, pw, tk_h, UP_BLUE);
        fill(dc, x0 + fb, tk_y + fb, pw - 2 * fb, tk_h - 2 * fb, theme().ink);
        let y0 = tk_y + fb + fpad;
        SetTextColor(dc, UP_BLUE);
        let mut r = RECT { left: ix, top: y0, right: ix + iw, bottom: y0 + u(20) };
        text_at(dc, &format!("TASKS ({})", fs.tasks.len()), &mut r, DT_SINGLELINE | DT_VCENTER);
        let (now, ..) = local_now();
        if fs.tasks.is_empty() {
            SetTextColor(dc, theme().dim);
            let mut r = RECT { left: ix, top: y0 + u(22), right: ix + iw, bottom: y0 + u(48) };
            text_at(dc, "NO OPEN TASKS. ADD ONE!", &mut r, DT_SINGLELINE | DT_VCENTER);
        }
        let mut ry = y0 + u(22);
        for ((id, _, due), (shown, th, rh)) in fs.tasks.iter().zip(&rows) {
            // checkbox and due time sit level with the first line
            let first = u(26).min(*rh);
            let cby = ry + (first - bs) / 2;
            fill(dc, ix, cby, bs, bs, CREAM);
            fill(dc, ix + u(2), cby + u(2), bs - u(4), bs - u(4), theme().panel);
            frects.push((RECT { left: ix - u(2), top: ry, right: ix + bs + u(6), bottom: ry + rh }, FAct::Task(*id)));
            let overdue = due.map_or(false, |d| d <= now);
            let dw = due_w(due);
            SetTextColor(dc, if overdue { RED } else { CREAM });
            let ty = ry + (rh - th) / 2;
            let mut tr = RECT { left: ix + bs + u(8), top: ty, right: ix + iw - dw, bottom: ty + th };
            text_at(dc, shown, &mut tr, DT_WORDBREAK | DT_EDITCONTROL);
            if let Some(d) = due {
                SetTextColor(dc, if overdue { RED } else { GREEN });
                let mut dr = RECT { left: ix + iw - dw, top: ry, right: ix + iw, bottom: ry + first };
                text_at(dc, &todo::fmt_due(*d, now), &mut dr, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
            }
            ry += rh;
        }
        if more > 0 {
            SetTextColor(dc, theme().dim);
            let ry = y0 + u(22) + body;
            let mut r = RECT { left: ix, top: ry, right: ix + iw, bottom: ry + u(18) };
            text_at(dc, &format!("+{more} MORE (PET MENU > TASKS)"), &mut r, DT_SINGLELINE | DT_VCENTER);
        }
        }
    }

    // --- pixel hub menu: one place to reach everything ---
    let (mrects, menu_top) = draw_hub(dc, &mut art, scale, ox, base_y, ch, flipy, &ms);

    // --- message bubble (reminder or fact), above the pet (below it when the pet is at the top) ---
    let mut btns: Vec<(RECT, u8)> = Vec::new();
    let mut fact_rect: Option<RECT> = None;
    let anchor_y = |bh: i32| -> i32 {
        if flipy { base_y + ch + u(12) } else { (base_y - u(12) - bh).max(u(2)) }
    };
    if let Some(shown) = alert_shown {
        let t = wide(&shown);
        let th = measure(dc, &t);
        let (head_h, btn_h, gap) = (alert_head_h, alert_btn_h, alert_gap);
        let fh = 2 * (bdr + pad) + head_h + th + gap + btn_h;
        // focus mode: the tasks card's slot; hub open: cover the top of the hub; else beside the pet
        let fy = focus_bubble_y.or(menu_top).unwrap_or_else(|| anchor_y(fh));
        fill(dc, fx + sh, fy + sh, fw, fh, theme().ink);
        fill(dc, fx, fy, fw, fh, ALERT_ORANGE);
        fill(dc, fx + bdr, fy + bdr, fw - 2 * bdr, fh - 2 * bdr, CREAM);
        SetTextColor(dc, theme().ink);
        let asks = {
            let s = ST.lock().unwrap();
            s.question && s.alert.is_none()
        };
        let head = wide(if asks { "A QUESTION" } else { "REMINDER" });
        let mut hr = RECT { left: fx + bdr + pad, top: fy + bdr + pad, right: fx + fw, bottom: fy + bdr + pad + head_h };
        DrawTextW(dc, head.as_ptr(), -1, &mut hr, DT_SINGLELINE | DT_NOPREFIX);
        let mut tr = RECT {
            left: fx + bdr + pad,
            top: fy + bdr + pad + head_h,
            right: fx + fw - bdr - pad,
            bottom: fy + bdr + pad + head_h + th,
        };
        DrawTextW(dc, t.as_ptr(), -1, &mut tr, DT_WORDBREAK | DT_NOPREFIX);
        // click options
        let inner = fw - 2 * (bdr + pad);
        let g2 = u(6);
        let bw3 = (inner - 2 * g2) / 3;
        let by0 = fy + fh - bdr - pad - btn_h;
        let labels = if asks { ["YES", "NO", "LATER"] } else { ["DONE", "+10 MIN", "LATER"] };
        for (i, (label, bg, fg)) in [(labels[0], BTN_GREEN, CREAM), (labels[1], theme().ink, CREAM), (labels[2], BTN_GRAY, theme().ink)]
            .into_iter()
            .enumerate()
        {
            let x0 = fx + bdr + pad + i as i32 * (bw3 + g2);
            fill(dc, x0, by0, bw3, btn_h, bg);
            SetTextColor(dc, fg);
            let l = wide(label);
            let mut r = RECT { left: x0, top: by0, right: x0 + bw3, bottom: by0 + btn_h };
            DrawTextW(dc, l.as_ptr(), -1, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX);
            btns.push((RECT { left: x0, top: by0, right: x0 + bw3, bottom: by0 + btn_h }, i as u8));
        }
    } else if let Some(f) = fact {
        let ft = wide(&f);
        let fh = measure(dc, &ft) + 2 * (pad + bdr);
        let fy = focus_bubble_y.unwrap_or_else(|| anchor_y(fh));
        fill(dc, fx + sh, fy + sh, fw, fh, theme().ink);
        fill(dc, fx, fy, fw, fh, theme().ink);
        fill(dc, fx + bdr, fy + bdr, fw - 2 * bdr, fh - 2 * bdr, CREAM);
        SetTextColor(dc, theme().ink);
        let mut r = RECT { left: fx + bdr + pad, top: fy + bdr + pad, right: fx + fw - bdr - pad, bottom: fy + fh };
        DrawTextW(dc, ft.as_ptr(), -1, &mut r, DT_WORDBREAK | DT_NOPREFIX);
        fact_rect = Some(RECT { left: fx, top: fy, right: fx + fw, bottom: fy + fh });
    }

    {
        let mut s = ST.lock().unwrap();
        s.btns = btns;
        s.pet_rect = pet_rect;
        s.hover_rect = hover_rect;
        s.fact_rect = fact_rect;
        s.mrects = mrects;
        s.frects = frects;
    }

    GdiFlush();
    let r = ps.rcPaint;
    BitBlt(screen, r.left, r.top, r.right - r.left, r.bottom - r.top, dc, r.left, r.top, SRCCOPY);
    EndPaint(hwnd, &ps);
}

/// A small speech bubble beside the pet's head, with a thin line along its bottom for how far
/// something has got. Returns the space it takes.
/// The size of the little things drawn around the pet.
fn ap_for(minimal: bool, pet_size: f32) -> i32 {
    ((if minimal { 2.0 } else { 3.0 }) * pet_size).round().max(1.0) as i32
}

/// Dots of the focus ring on the floor around a pet `cw` wide: (x and y from its feet, colour,
/// behind the pet). They fill up clockwise from the back as `done` goes from 0 to 1.
fn focus_ring(cw: i32, dot: i32, done: f32, accent: u32, u: &dyn Fn(i32) -> i32) -> Vec<(i32, i32, u32, bool)> {
    const DOTS: usize = 28;
    let (rx, ry) = ((cw / 2 + u(10)) as f32, u(4).max(dot + 1) as f32);
    let lit = (done.clamp(0.0, 1.0) * DOTS as f32).round() as usize;
    (0..DOTS)
        .map(|i| {
            // from the back middle, round to the right and the front
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 / DOTS as f32 * std::f32::consts::TAU;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            let c = if i < lit { accent } else { theme().panel_light };
            (x.round() as i32 - dot / 2, y.round() as i32 - dot / 2, c, y < 0.0)
        })
        .collect()
}

#[cfg(test)]
mod ring_tests {
    use super::*;

    #[test]
    fn the_focus_ring_fills_with_the_round_and_stays_in_the_window() {
        let u = |v: i32| v;
        let empty = focus_ring(40, 2, 0.0, 1, &u);
        let half = focus_ring(40, 2, 0.5, 1, &u);
        let full = focus_ring(40, 2, 1.0, 1, &u);
        let lit = |r: &[(i32, i32, u32, bool)]| r.iter().filter(|d| d.2 == 1).count();
        assert_eq!((lit(&empty), lit(&half), lit(&full)), (0, 14, 28));
        // it starts behind the pet and some of it is in front
        assert!(half[0].3 && full.iter().any(|d| !d.3));
        // within the room the pet's window has around its feet
        for d in &full {
            assert!(d.0.abs() <= 40 / 2 + 10 + 2 && d.1.abs() + 2 <= crate::body::PAD_BOTTOM, "{d:?}");
        }
    }
}

unsafe fn side_bubble(dc: HDC, label: &str, accent: u32, (done, total): (u64, u64), flipx: bool, (cx, cw, cy): (i32, i32, i32), u: &dyn Fn(i32) -> i32) -> RECT {
    // measured the way the Linux and macOS port can too
    let wl: Vec<u16> = label.encode_utf16().chain([0]).collect();
    let mut m = RECT { left: 0, top: 0, right: 10_000, bottom: 100 };
    DrawTextW(dc, wl.as_ptr(), -1, &mut m, DT_SINGLELINE | DT_CALCRECT);
    let (pw, ph, b, tail) = (m.right - m.left + u(16), u(22), u(1).max(1), u(6));
    let x = if flipx { cx + cw + tail } else { cx - tail - pw };
    let y = cy + u(2);
    fill(dc, x, y, pw, ph, theme().panel_edge);
    fill(dc, x + b, y + b, pw - 2 * b, ph - 2 * b, theme().ink);
    // the tail, in steps, pointing at the pet
    for i in 0..3 {
        let len = u(2) * (3 - i);
        let tx = if flipx { x - len } else { x + pw };
        fill(dc, tx, y + ph - u(9) + i * u(2), len, u(2), theme().panel_edge);
    }
    let got = if total == 0 { 0 } else { ((pw - 4 * b) as u64 * done.min(total) / total) as i32 };
    fill(dc, x + 2 * b, y + ph - 3 * b, got, b, accent);
    SetTextColor(dc, accent);
    let mut r = rc(x, y, pw, ph - b);
    text_at(dc, label, &mut r, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
    rc(x - tail, y, pw + 2 * tail, ph)
}
