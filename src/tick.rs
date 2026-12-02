//! The half-second heartbeat: network, mood, reminders, break coach, tour, do-not-disturb.

use crate::prelude::*;

// ======================================================================
// periodic tick: network, usage, facts, reminders, fullscreen check
// ======================================================================

/// Half-seconds left of showing the chosen opacity even with the hub open (so changing it is visible).
pub(crate) static OPACITY_PREVIEW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

static WAS_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Half-seconds until the pet comes back out of hiding.
static COAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// When screen time was last counted.
static COUNTED: Mutex<Option<Instant>> = Mutex::new(None);

static LAST_ALPHA: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

/// Dim the idle pet to the chosen opacity; menus, messages and focus cards stay fully readable.
unsafe fn apply_opacity(hwnd: HWND) {
    let want = {
        let s = ST.lock().unwrap();
        let previewing = OPACITY_PREVIEW.load(Relaxed) > 0;
        if previewing {
            OPACITY_PREVIEW.fetch_sub(1, Relaxed);
        }
        let loud_focus = s.focus && !(s.focus_calm && s.pomo_running && !s.hover);
        if !previewing && (s.menu || s.alert.is_some() || s.msg_left > 0 || s.fact_left > 0 || loud_focus) {
            255
        } else {
            (OPACITIES[s.opacity.min(OPACITIES.len() - 1)] * 255 / 100) as i32
        }
    };
    if LAST_ALPHA.swap(want, Relaxed) != want {
        SetLayeredWindowAttributes(hwnd, KEY, want as u8, LWA_COLORKEY | LWA_ALPHA);
    }
}

pub(crate) unsafe fn on_tick(hwnd: HWND) {
    apply_opacity(hwnd);
    if !friend::is_friend() {
        clips::look(hwnd);
    }
    // the interface counters cost a few ms to read, so sample them every other tick (1 s)
    let poll_net = ST.lock().unwrap().tick % 2 == 0;
    let net = if poll_net { net_sample() } else { None };
    let (now, dkey, mkey) = local_now();
    // a test must not depend on whether somebody is at the PC
    let idle = if std::env::var_os("PIXEL_PET_TEST").is_some() { 0 } else { idle_secs() };
    let (ram, bat) = (ram_percent(), battery());
    let mut cpu_prev = ST.lock().unwrap().cpu_prev;
    let cpu_now = cpu_percent(&mut cpu_prev);
    let mut beep = false;
    let (dnd_on, list) = {
        let s = ST.lock().unwrap();
        (s.dnd_on, s.hide_for.clone())
    };
    // what is in front changes slowly and costs a few system calls, so look once a second
    let look = ST.lock().unwrap().tick % 2 == 1;
    let (busy, app, why, title) = if !look { (WAS_BUSY.load(Relaxed), String::new(), String::new(), String::new()) } else if std::env::var_os("PIXEL_PET_TEST").is_some_and(|v| v != "busy") { (false, String::new(), String::new(), String::new()) } else { busy_with(&list) };
    WAS_BUSY.store(busy, Relaxed);
    // hide at once, but only come back when the coast has been clear for a moment
    let wait = if dnd_on && busy { 4 } else { COAST.load(Relaxed).saturating_sub(1) };
    COAST.store(wait, Relaxed);
    // asked to show itself while it was hiding: it stays out until it is hidden again
    let full = wait > 0 && !ST.lock().unwrap().shown_anyway;
    let mut close_hub = false;
    {
        let mut s = ST.lock().unwrap();
        if busy && !why.is_empty() {
            s.quiet_why = why;
        }
        s.quiet = full;
        let exe = app.rsplit('\\').next().unwrap_or("");
        if !exe.is_empty() && !exe.eq_ignore_ascii_case("explorer.exe") {
            s.last_app = exe.to_string();
            s.last_path = app.clone();
        }
        let chatty = presence::chatty(s.minimal, s.hidden);
        let hush = hushed(&s, now);
        s.tick += 1;
        if let Some((d_in, d_out, secs)) = net {
            if secs <= 5.0 {
                // bytes per second over the time that really passed (ticks arrive late)
                let secs = secs.max(0.25);
                s.speed = s.speed * 0.4 + d_in as f64 / secs * 0.6;
                s.up = s.up * 0.4 + d_out as f64 / secs * 0.6;
            } else {
                // the PC slept or the pet was stuck: those bytes were not this second's speed
                s.speed = 0.0;
                s.up = 0.0;
            }
            if s.day_key != dkey {
                s.day_key = dkey;
                s.day_rx = 0;
                s.day_tx = 0;
            }
            if s.mon_key != mkey {
                s.mon_key = mkey;
                s.mon_rx = 0;
                s.mon_tx = 0;
            }
            s.day_rx += d_in;
            s.day_tx += d_out;
            s.mon_rx += d_in;
            s.mon_tx += d_out;
        }
        if s.speed < 500.0 {
            s.speed = 0.0;
        }
        if s.up < 500.0 {
            s.up = 0.0;
        }

        // the pet's inner life: mood, sleep, and speech
        s.msg_left = s.msg_left.saturating_sub(1);
        let focusing = s.focus && s.pomo_running;
        // left alone for long enough, it dozes off until it is rested or someone touches it
        let patience = NAP_AFTER[s.nap_after] as f32;
        let lonely = patience > 0.0 && s.body.ignored > patience;
        if lonely && s.mood.energy >= 100.0 {
            s.body.ignored = 0.0;
        }
        let idle_felt = if lonely { idle.max(300) } else { idle };
        if let Some(ev) = s.mood.tick(idle_felt, ((now / 60) % 24) as u32, focusing) {
            if !full && !hush {
                say(&mut s, ev);
            }
        }
        s.mood.last_run = now;
        s.cpu_prev = cpu_prev;
        if let Some(c) = cpu_now {
            s.cpu = c;
        }
        s.ram = ram;
        s.hot = body::heat(s.hot, s.cpu);
        let plugged_in = body::just_plugged(s.battery, bat);
        s.battery = bat;
        if plugged_in && s.react_on {
            body::react(&mut s, Clip::Charge);
        }

        // break coach (never interrupts a running focus round) and system alerts
        let deep_focus = s.focus && s.pomo_running && s.pomo_phase == 0;
        let every: [u32; 4] = std::array::from_fn(|i| if s.care_on { care::EVERY[i][s.care_every[i]] } else { 0 });
        // what cannot be said now is kept for later
        let hold = deep_focus || s.alert.is_some() || full || !chatty || s.eye_left > 0 || hush;
        let care = s.coach.tick(idle, hold, every);
        if s.water.0 != dkey {
            s.water = (dkey, 0);
        }
        let cpu_now_pct = s.cpu;
        let alert_sys = s.watch.tick(cpu_now_pct, ram, bat);
        if s.alert.is_none() && !full && chatty {
            if let Some(c) = care {
                let n = s.coach.said;
                say_text(&mut s, care::care_text(c, n), 24);
                match c {
                    care::Care::Eyes => s.eye_left = care::EYE_REST + 6,
                    care::Care::Water => body::react(&mut s, Clip::Sip),
                    care::Care::Stretch => body::react(&mut s, Clip::Dance),
                    care::Care::Posture => body::react(&mut s, Clip::Boing),
                }
            } else if let (Some(a), true) = (alert_sys, s.sys_on && !hush) {
                say_text(&mut s, &care::sys_text(a), 24);
            }
        }

        // screen time: the program in front, while somebody is there
        // a focus round running on this pet (the second pet leaves it all to the first)
        let in_round = s.focus && s.pomo_running && s.pomo_phase == 0 && !friend::is_friend();
        // somebody is here: they touched something lately, or they are watching a film
        crate::media::WATCH.store(idle >= 60 && !friend::is_friend(), Relaxed);
        let here = present(idle, busy);
        if look && here && !friend::is_friend() && s.stats.seen(now) {
            save_stats(&s); // a new day began: keep its start even if the PC goes off soon
        }
        if look {
            let secs = COUNTED.lock().unwrap().replace(Instant::now()).map_or(0, |t| t.elapsed().as_secs_f32().round() as u32);
            if here && secs <= 5 && !friend::is_friend() {
                if let Some(exe) = screentime::program(&app) {
                    if s.screen_on {
                        s.screen.add((now / 1440) as u32, &exe, secs);
                    }
                    if in_round {
                        s.round.add(&exe, secs); // for the few words at the end of the round
                    }
                }
            }
        }

        // Windows' own do not disturb, for the length of a round
        let want = s.hush_on && in_round;
        if crate::hush::tend(want, &mut s.hushed) {
            save_cfg(&s); // so a crash mid-round still gives the notifications back next time
        }

        // blocking: a panel over the distraction itself, while a round runs
        let mut covering = false;
        if look {
            let exe = app.rsplit(['\\', '/']).next().unwrap_or("");
            let apps = s.block_apps.then_some(&s.distract[..]);
            let found = if in_round && s.block_on { crate::block::blocked(exe, &title, s.block_sites, &s.block_own, apps) } else { None };
            match found.filter(|(name, _)| !crate::block::passed(name)) {
                Some((name, browser)) => {
                    covering = true;
                    let mins = pomo_remaining(&s).div_ceil(60);
                    if crate::block::cover(&name, browser, mins, s.block_pass) {
                        s.round.blocks += 1;
                    }
                }
                None => crate::block::uncover(),
            }
        }

        // drifting off in a focus round: what is in front is known once a second
        if look {
            let focusing = s.nudge_on && in_round;
            let exe = app.rsplit(['\\', '/']).next().unwrap_or("");
            // what is covered needs no word as well
            let away = if focusing && !covering { nudge::distraction(exe, &title, &s.distract) } else { None };
            if let Some(name) = s.nudge.tick(focusing, away) {
                if s.alert.is_none() && !full && !s.menu && s.eye_left == 0 {
                    let (mins, said) = (pomo_remaining(&s).div_ceil(60), s.nudge.said);
                    s.fact_left = 0;
                    say_text(&mut s, &nudge::text(&name, mins, said), 16);
                    body::react(&mut s, Clip::Sad);
                }
            }
        }

        // meetings
        if s.alert.is_none() && !full {
            if let Some(t) = calendar::due(calendar::BEFORE[s.cal_before]) {
                s.eye_left = 0;
                say_text(&mut s, &t, 40);
                body::react(&mut s, Clip::Wave);
                beep = true;
            }
        }

        // builds
        if s.alert.is_none() && !full && s.msg_left == 0 && s.eye_left == 0 && !hush {
            if let Some((passed, words)) = builds::due() {
                say_text(&mut s, &words, 20);
                body::react(&mut s, if passed { Clip::Dance } else { Clip::Dizzy });
                if passed {
                    sound::play(Sound::Happy);
                    body::gain(&mut s, 2);
                } else {
                    beep = true;
                }
            }
        }

        // a big download, or a copy, has finished
        if s.alert.is_none() && !full && s.msg_left == 0 && s.eye_left == 0 && !hush {
            if let Some(words) = downloads::due() {
                body::react(&mut s, Clip::Cheer);
                say_text(&mut s, &words, 16);
                sound::play(Sound::Happy);
            }
        }

        // a breathing session that has run its time
        if let Some((began, secs)) = s.breathe {
            if began.elapsed().as_secs() >= secs as u64 {
                s.breathe = None;
                let mins = secs / 60;
                let day = (now / 1440) as u32;
                let today = if s.mindful.0 == day { s.mindful.1 } else { 0 };
                s.mindful = (day, today + mins, s.mindful.2 + mins);
                let words = if mins == 1 { "That was a calm minute. Well done.".to_string() } else { format!("That was {mins} calm minutes. Well done.") };
                say_text(&mut s, &words, 16);
                body::react(&mut s, Clip::Stretch);
                sound::play(Sound::Happy);
                body::gain(&mut s, 2);
                save_cfg(&s);
            }
        }

        // a drive is nearly full
        if s.alert.is_none() && !full && chatty && s.sys_on && s.msg_left == 0 && s.eye_left == 0 && !hush && !(s.focus && s.pomo_running) {
            if let Some(words) = disks::due() {
                body::react(&mut s, Clip::Sad);
                say_text(&mut s, &words, 24);
            }
        }

        // day and night, the seasons, and the days worth a party
        let hour = (now / 60).rem_euclid(24) as u32;
        s.look = seasons::look(s.seasons_on, dkey, hour, s.south, s.birthday, s.born);
        if let Some(l) = s.look.filter(|_| !friend::is_friend()) {
            let calm = s.alert.is_none() && !full && chatty && s.msg_left == 0 && s.eye_left == 0 && !s.menu && !(s.focus && s.pomo_running) && s.intro == intro::DONE && !hush;
            let season = seasons::index(l.season);
            if let Some(day) = l.special.filter(|_| s.greeted != dkey) {
                if calm {
                    s.greeted = dkey;
                    body::celebrate(&mut s, seasons::party(day));
                    say_text(&mut s, &seasons::greeting(day), 20);
                    save_cfg(&s);
                }
            } else if s.season_said != season && (s.season_said == 0 || calm) {
                // the first time it only takes note
                if s.season_said != 0 {
                    say_text(&mut s, seasons::arrived(l.season), 16);
                }
                s.season_said = season;
                save_cfg(&s);
            }
        }

        // thirsty plants, once a day in the afternoon
        let today = (now / 1440) as u32;
        if hour >= 15 && !hush && s.garden_told != today && s.garden.thirsty(today) > 0 && s.talk_on && chatty && !full && s.alert.is_none() && s.msg_left == 0 && !s.menu && !(s.focus && s.pomo_running) && s.intro == intro::DONE && !friend::is_friend() {
            s.garden_told = today;
            say_text(&mut s, "My plants are thirsty. Pet, Garden.", 14);
        }

        // a newer version
        update::daily(s.updates, dkey);
        let calm = s.alert.is_none() && !full && chatty && s.msg_left == 0 && s.fact_left == 0 && s.eye_left == 0 && !s.menu && !s.focus && s.intro == intro::DONE && !hush;
        if calm && !s.question {
            let told = s.update_told.clone();
            if let Some(v) = update::due(&told) {
                say_text(&mut s, &format!("Pixel Pet {v} is out! Settings, Keys and startup, Updates."), 24);
                s.update_told = v;
                save_cfg(&s);
            } else if s.updates == update::ASK && s.tick > 2400 && std::env::var_os("PIXEL_PET_TEST").is_none() && !friend::is_friend() {
                s.question = true; // twenty minutes after the start, once
            }
        }

        // counting an eye break down, and looking away itself
        if s.eye_left > 0 {
            s.eye_left -= 1;
            let left = s.eye_left;
            if s.alert.is_some() || full {
                s.eye_left = 0;
            } else if left == 0 {
                say_text(&mut s, "Done! Your eyes say thank you.", 8);
                body::gain(&mut s, 2);
            } else if left < care::EYE_REST {
                if left % 12 == 0 {
                    body::react(&mut s, Clip::Look);
                }
                let secs = left.div_ceil(2);
                s.msg = format!("Look far away... {secs}");
                s.msg_left = 4;
                s.fact_left = 0;
            }
        }

        // the pet notices big AI-token days (never at startup, never over another message)
        if s.tokens_on && s.intro == intro::DONE {
            let total = {
                let t = TOK.lock().unwrap();
                if t.found { Some(t.sum(1).fresh()) } else { None }
            };
            if let Some(total) = total {
                let lvl = tokens::milestone(total);
                if s.tok_day != dkey {
                    s.tok_day = dkey;
                    s.tok_mile = lvl; // a new day starts from what is already there
                }
                if !s.tok_seen {
                    s.tok_seen = true;
                    s.tok_mile = lvl;
                } else if lvl > s.tok_mile && chatty && s.alert.is_none() && !full && s.msg_left == 0 && !s.menu && !hush {
                    s.tok_mile = lvl;
                    say_text(&mut s, &tokens::milestone_text(lvl), 24);
                }
            }
        }

        // first-run tour: a few friendly bubbles, one after another
        let can_speak = s.alert.is_none() && !full && !s.hidden && s.msg_left == 0 && !s.menu;
        let (mut step, mut wait) = (s.intro, s.intro_wait);
        let said = intro::advance(&mut step, &mut wait, can_speak);
        s.intro_wait = wait;
        if let Some(i) = said {
            say_text(&mut s, intro::STEPS[i], intro::STEP_TICKS);
        }
        if step != s.intro {
            s.intro = step;
            if step == intro::DONE {
                save_cfg(&s); // remember the tour is over, even if the app is closed right now
            }
        }

        // facts
        if s.fact_left > 0 {
            s.fact_left -= 1;
        } else if s.facts_on && chatty && !hush && intro::facts_allowed(s.intro, s.intro_wait) && !full && !s.focus && s.alert.is_none() && s.msg_left == 0 && s.tick % FACT_EVERY == 10 {
            next_fact(&mut s);
            s.fact_left = FACT_FOR;
        }

        // pomodoro finished?
        if s.pomo_running && pomo_remaining(&s) == 0 {
            let was_focus = s.pomo_phase == 0;
            let mins = (pomo_len(&s) / 60) as u32; // before the break begins
            // the round in a few words, before a new one forgets it
            let summary = (was_focus && !friend::is_friend()).then(|| s.round.summary(mins, s.nudge.said));
            pomo_advance(&mut s, true);
            if was_focus {
                s.stats.at_hours(now.rem_euclid(1440) as u32, mins);
                let ev = s.mood.on_focus_done();
                body::gain(&mut s, wardrobe::XP_FOCUS);
                say(&mut s, ev);
                if let Some(t) = summary {
                    let t = if s.game_on && s.focus { format!("{t} Break time: PLAY on the timer for a quick game.") } else { t };
                    say_text(&mut s, &t, 30);
                }
                if s.stats.record((now / 1440) as u32, mins) {
                    let g = s.stats.goal;
                    say_text(&mut s, &format!("Daily goal reached: {g} focus sessions! Amazing."), 24);
                }
                save_stats(&s);
            }
            beep = true;
        }

        // reminders: first overdue, not-yet-shown item
        if s.alert.is_none() && !full {
            if let Some(t) = s.todos.iter_mut().find(|t| !t.done && !t.fired && t.due.map_or(false, |d| d <= now)) {
                t.fired = true;
                let id = t.id;
                s.alert = Some(id);
                s.fact_left = 0;
                beep = true;
            }
        }

        if s.menu {
            s.menu_ticks += 1;
            close_hub = s.menu_ticks > 80 && s.alert.is_none();
        }
        if s.tick % 120 == 0 {
            save_cfg(&s);
            save_usage(&s);
            save_stats(&s); // the end of the day moves on all the time
        }
    }
    if close_hub {
        reanchor(hwnd, close_menu);
    }
    presence::sync(hwnd); // slip away behind fullscreen games, come out for reminders, stay on top
    if beep && !full {
        MessageBeep(MB_ICONASTERISK);
        refresh_list();
    }
    InvalidateRect(hwnd, null(), 0);
}
