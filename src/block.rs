//! Blocking distractions in a focus round: when a site or program the user chose is in front, a
//! panel covers its window and says how much of the round is left, with a button to close the tab
//! (or put the program away) and, if allowed, a five-minute pass. Only the window title and the
//! program's name are looked at, as for the nudge; nothing is kept. Nothing is blocked outside a
//! focus round, and the panel never covers anything but the distraction itself.

use crate::nudge::SITES;

/// All of the known sites, one bit each.
pub(crate) const ALL_SITES: u32 = (1 << SITES.len()) - 1;
/// How many sites of their own a user may add.
pub(crate) const MOST_OWN: usize = 6;

/// "https://www.LinkedIn.com/feed/" or "linkedin" -> "linkedin": the word a browser shows in its
/// title for that site. None if there is no such word.
pub(crate) fn site_key(text: &str) -> Option<String> {
    let t = text.trim().to_lowercase();
    let t = t.split("://").last().unwrap_or(&t);
    let host = t.split(['/', '?', '#', ' ']).next().unwrap_or("");
    let host = host.strip_prefix("www.").unwrap_or(host);
    let host = host.strip_prefix("m.").unwrap_or(host);
    // the name of the site, without what it ends in: "linkedin.com" and "bbc.co.uk" -> the first part
    let name = host.split('.').next().unwrap_or("");
    let ok = name.len() >= 2 && name.len() <= 24 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    ok.then(|| name.to_string())
}

/// What in front is blocked, if anything: (its name, is it a page in a browser).
pub(crate) fn blocked(exe: &str, title: &str, sites: u32, own: &[String], apps: Option<&[String]>) -> Option<(String, bool)> {
    // a browser is never blocked as a whole, even if it is on the list: a course or LeetCode in it
    // is work. In a browser only the chosen sites count.
    let browser = crate::rules::is_browser(exe);
    if let Some(list) = apps.filter(|_| !browser) {
        if crate::rules::is_listed(list, exe) {
            let name = exe.rsplit_once('.').map_or(exe, |(n, _)| n);
            return Some((name.to_string(), false));
        }
    }
    if !browser {
        return None;
    }
    let t = title.to_lowercase();
    for (i, (key, name)) in SITES.iter().enumerate() {
        if sites & (1 << i) == 0 {
            continue;
        }
        // X's pages end in " / X", before the browser's own name
        let x = *key == "twitter" && (t.ends_with(" / x") || t.contains(" / x - ") || t.contains(" / x \u{2014} "));
        if x || t.contains(key) {
            return Some((name.to_string(), true));
        }
    }
    own.iter().find(|k| !k.is_empty() && t.contains(k.as_str())).map(|k| {
        let mut c = k.chars();
        let name = c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect());
        (name, true)
    })
}

#[cfg(windows)]
pub(crate) use cover::{cover, passed, register, round_over, uncover};

#[cfg(not(windows))]
mod none {
    pub(crate) fn cover(_: &str, _: bool, _: u64, _: bool) -> bool {
        false
    }
    pub(crate) fn uncover() {}
    pub(crate) fn passed(_: &str) -> bool {
        false
    }
    pub(crate) fn round_over() {}
}
#[cfg(not(windows))]
pub(crate) use none::{cover, passed, round_over, uncover};

#[cfg(windows)]
mod cover {
    use crate::prelude::*;

    /// A pass lets the distraction be for this long.
    const PASS_SECS: u64 = 5 * 60;

    struct Over {
        wnd: isize,
        target: isize,
        name: String,
        browser: bool,
        mins: u64,
        pass: bool, // may a pass be asked for
        hot: i32,
    }

    static OVER: Mutex<Over> = Mutex::new(Over { wnd: 0, target: 0, name: String::new(), browser: true, mins: 0, pass: false, hot: -1 });
    /// Passes given in this round: name, until when.
    static PASSES: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());

    const CLOSE: i32 = 1;
    const PASS: i32 = 2;

    pub(crate) unsafe fn register(hinst: HINSTANCE) {
        let class = wide("PixelBlockWnd");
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

    /// Is a pass for it running?
    pub(crate) fn passed(name: &str) -> bool {
        // a used pass stays in the list until the round is over: one per round
        let now = Instant::now();
        PASSES.lock().unwrap().iter().any(|(n, until)| n == name && *until > now)
    }

    fn pass_used(name: &str) -> bool {
        PASSES.lock().unwrap().iter().any(|(n, _)| n == name)
    }

    /// A new round: new passes.
    pub(crate) fn round_over() {
        PASSES.lock().unwrap().clear();
        uncover();
    }

    /// Cover the window in front, which shows `name`. Returns true if it was not covered yet (a block
    /// to count). The lock is never held while Windows is asked anything that calls `proc` back.
    pub(crate) fn cover(name: &str, browser: bool, mins: u64, pass_ok: bool) -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            let (mut w, fresh) = {
                let mut o = OVER.lock().unwrap();
                if fg.is_null() || fg as isize == o.wnd {
                    return false;
                }
                let fresh = o.target != fg as isize || o.name != name || IsWindowVisible(o.wnd as HWND) == 0;
                o.target = fg as isize;
                o.name = name.to_string();
                o.browser = browser;
                o.mins = mins;
                o.pass = pass_ok && !pass_used(name);
                (o.wnd as HWND, fresh)
            };
            if w.is_null() {
                w = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                    wide("PixelBlockWnd").as_ptr(),
                    wide("Pixel Pet - Focus").as_ptr(),
                    WS_POPUP,
                    0, 0, 10, 10,
                    null_mut(), null_mut(), GetModuleHandleW(null()), null(),
                );
                SetLayeredWindowAttributes(w, 0, 246, LWA_ALPHA);
                SetTimer(w, 1, 150, None);
                OVER.lock().unwrap().wnd = w as isize;
            }
            follow(w, fg);
            InvalidateRect(w, null(), 0);
            if fresh {
                sound::play(Sound::Hit);
            }
            fresh
        }
    }

    pub(crate) fn uncover() {
        let w = OVER.lock().unwrap().wnd as HWND;
        if !w.is_null() {
            unsafe {
                if IsWindowVisible(w) != 0 {
                    ShowWindow(w, SW_HIDE);
                }
            }
        }
    }

    /// Lie exactly over the target's window.
    unsafe fn follow(w: HWND, target: HWND) {
        let mut r: RECT = zeroed();
        if windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute(target, 9, &mut r as *mut RECT as *mut _, size_of::<RECT>() as u32) != 0 {
            GetWindowRect(target, &mut r);
        }
        SetWindowPos(w, HWND_TOPMOST, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }

    /// Where the two buttons are, in a window of this size.
    fn buttons(w: i32, h: i32, k: f32, pass: bool) -> Vec<(i32, RECT)> {
        let u = |v: i32| (v as f32 * k).round() as i32;
        let (bw, bh, gap) = (u(170), u(36), u(14));
        let n = if pass { 2 } else { 1 };
        let total = n * bw + (n - 1) * gap;
        let (x0, y) = ((w - total) / 2, h / 2 + u(34));
        let mut out = vec![(CLOSE, RECT { left: x0, top: y, right: x0 + bw, bottom: y + bh })];
        if pass {
            let x = x0 + bw + gap;
            out.push((PASS, RECT { left: x, top: y, right: x + bw, bottom: y + bh }));
        }
        out
    }

    unsafe fn scale(w: HWND) -> f32 {
        let dc = GetDC(w);
        let dpi = GetDeviceCaps(dc, LOGPIXELSY as i32);
        ReleaseDC(w, dc);
        (dpi as f32 / 96.0).max(1.0)
    }

    unsafe fn paint(w: HWND) {
        let (name, browser, mins, pass, hot) = {
            let o = OVER.lock().unwrap();
            (o.name.clone(), o.browser, o.mins, o.pass, o.hot)
        };
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(w, &mut ps);
        let mut r: RECT = zeroed();
        GetClientRect(w, &mut r);
        let (cw, ch) = (r.right, r.bottom);
        let k = scale(w);
        let u = |v: i32| (v as f32 * k).round() as i32;
        let t = theme();
        fill(dc, 0, 0, cw, ch, t.ink);
        // a card in the middle
        let (pw, ph) = (u(440).min(cw - u(20)), u(190));
        let (px, py) = ((cw - pw) / 2, ch / 2 - u(100));
        fill(dc, px, py, pw, ph, TOMATO);
        fill(dc, px + u(3), py + u(3), pw - u(6), ph - u(6), t.panel);
        SetBkMode(dc, TRANSPARENT as i32);
        let font = |size: i32, weight: i32| CreateFontW(-u(size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 3, 49, wide("Consolas").as_ptr());
        let (big, small) = (font(22, 700), font(14, 400));
        let old = SelectObject(dc, big);
        SetTextColor(dc, CREAM);
        let mut tr = RECT { left: px, top: py + u(22), right: px + pw, bottom: py + u(52) };
        text_at(dc, &format!("{} IS BLOCKED", name.to_uppercase()), &mut tr, DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_END_ELLIPSIS);
        SelectObject(dc, small);
        SetTextColor(dc, t.hint);
        let left = if mins <= 1 { "Less than a minute".to_string() } else { format!("{mins} minutes") };
        let mut tr = RECT { left: px + u(16), top: py + u(58), right: px + pw - u(16), bottom: py + u(100) };
        text_at(dc, &format!("{left} left in this focus round.\nIt will still be here afterwards."), &mut tr, DT_CENTER | DT_WORDBREAK);
        for (id, b) in buttons(cw, ch, k, pass) {
            let (label, bg) = if id == CLOSE { (if browser { "CLOSE THIS TAB" } else { "PUT IT AWAY" }, BTN_GREEN) } else { ("5 MORE MIN", t.panel_light) };
            pixel_button(dc, &b, label, bg, hot == id);
        }
        SetTextColor(dc, t.dim);
        let mut tr = RECT { left: 0, top: py + ph + u(10), right: cw, bottom: py + ph + u(30) };
        text_at(dc, "Change this in Pixel Pet: Settings > Timer, breaks, quiet", &mut tr, DT_SINGLELINE | DT_CENTER | DT_END_ELLIPSIS);
        SelectObject(dc, old);
        DeleteObject(big);
        DeleteObject(small);
        EndPaint(w, &ps);
    }

    unsafe fn hit(w: HWND, x: i32, y: i32) -> i32 {
        let pass = OVER.lock().unwrap().pass;
        let mut r: RECT = zeroed();
        GetClientRect(w, &mut r);
        buttons(r.right, r.bottom, scale(w), pass).into_iter().find(|(_, b)| contains(b, x, y)).map_or(-1, |(id, _)| id)
    }

    /// The panel's own clicks.
    unsafe fn press(w: HWND, id: i32) {
        let (target, browser, name) = {
            let o = OVER.lock().unwrap();
            (o.target as HWND, o.browser, o.name.clone())
        };
        ShowWindow(w, SW_HIDE);
        match id {
            CLOSE if browser => {
                // the browser still has the keyboard (the panel never takes it): Ctrl+W closes the tab
                SetForegroundWindow(target);
                for (vk, up) in [(VK_CONTROL, false), (b'W' as u16, false), (b'W' as u16, true), (VK_CONTROL, true)] {
                    keybd_event(vk as u8, 0, if up { KEYEVENTF_KEYUP } else { 0 }, 0);
                }
            }
            CLOSE => {
                ShowWindow(target, SW_MINIMIZE);
            }
            PASS => {
                PASSES.lock().unwrap().push((name, Instant::now() + Duration::from_secs(PASS_SECS)));
            }
            _ => {}
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        let (mx, my) = ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32);
        match msg {
            WM_PAINT => {
                paint(hwnd);
                0
            }
            WM_ERASEBKGND => 1,
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            WM_TIMER => {
                if IsWindowVisible(hwnd) != 0 {
                    // only while the distraction is in front; follow it if it moves
                    let target = OVER.lock().unwrap().target as HWND;
                    let fg = GetForegroundWindow();
                    if fg != target && fg != hwnd {
                        ShowWindow(hwnd, SW_HIDE);
                    } else if IsIconic(target) != 0 {
                        ShowWindow(hwnd, SW_HIDE);
                    } else {
                        let mut a: RECT = zeroed();
                        let mut b: RECT = zeroed();
                        GetWindowRect(hwnd, &mut a);
                        if windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute(target, 9, &mut b as *mut RECT as *mut _, size_of::<RECT>() as u32) != 0 {
                            GetWindowRect(target, &mut b);
                        }
                        if (a.left, a.top, a.right, a.bottom) != (b.left, b.top, b.right, b.bottom) {
                            follow(hwnd, target);
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                }
                0
            }
            WM_MOUSEMOVE => {
                let h = hit(hwnd, mx, my);
                let changed = {
                    let mut o = OVER.lock().unwrap();
                    std::mem::replace(&mut o.hot, h) != h
                };
                if changed {
                    InvalidateRect(hwnd, null(), 0);
                }
                0
            }
            WM_LBUTTONUP => {
                let h = hit(hwnd, mx, my);
                if h > 0 {
                    press(hwnd, h);
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_or_a_word_becomes_the_name_the_title_shows() {
        assert_eq!(site_key("https://www.LinkedIn.com/feed/").as_deref(), Some("linkedin"));
        assert_eq!(site_key("m.facebook.com").as_deref(), Some("facebook"));
        assert_eq!(site_key("  discord ").as_deref(), Some("discord"));
        assert_eq!(site_key("bbc.co.uk/news").as_deref(), Some("bbc"));
        assert_eq!(site_key("x"), None);
        assert_eq!(site_key(""), None);
    }

    #[test]
    fn only_the_chosen_sites_and_programs_are_blocked() {
        let insta = SITES.iter().position(|s| s.0 == "instagram").unwrap();
        let yt = SITES.iter().position(|s| s.0 == "youtube").unwrap();
        let only_insta = 1 << insta;
        assert_eq!(blocked("chrome.exe", "Instagram • Photos - Google Chrome", only_insta, &[], None), Some(("Instagram".into(), true)));
        assert_eq!(blocked("chrome.exe", "Lofi beats - YouTube - Google Chrome", only_insta, &[], None), None);
        assert_eq!(blocked("chrome.exe", "Lofi beats - YouTube - Google Chrome", only_insta | 1 << yt, &[], None), Some(("YouTube".into(), true)));
        // a site of the user's own
        let own = vec!["linkedin".to_string()];
        assert_eq!(blocked("msedge.exe", "Feed | LinkedIn - Microsoft Edge", 0, &own, None), Some(("Linkedin".into(), true)));
        // the same words in a program that is not a browser are left alone
        assert_eq!(blocked("code.exe", "instagram.rs - Visual Studio Code", ALL_SITES, &own, None), None);
        // a browser on the list is not blocked as a whole: work in it stays open
        let edge = vec!["msedge.exe".to_string()];
        assert_eq!(blocked("msedge.exe", "LeetCode - Two Sum - Microsoft Edge", 0, &[], Some(&edge)), None);
        assert_eq!(blocked("msedge.exe", "Python Course | Udemy - Microsoft Edge", ALL_SITES, &[], Some(&edge)), None);
        assert_eq!(blocked("msedge.exe", "Instagram - Microsoft Edge", ALL_SITES, &[], Some(&edge)).map(|b| b.0), Some("Instagram".into()));
        // programs on the distract list, if asked for
        let apps = vec!["Discord.exe".to_string()];
        assert_eq!(blocked("discord.exe", "General", 0, &[], Some(&apps)), Some(("discord".into(), false)));
        assert_eq!(blocked("discord.exe", "General", 0, &[], None), None);
    }

    #[test]
    fn x_is_found_by_how_its_titles_end() {
        let x = 1 << SITES.iter().position(|s| s.0 == "twitter").unwrap();
        assert_eq!(blocked("firefox.exe", "Home / X — Mozilla Firefox", x, &[], None).map(|b| b.0), Some("X".into()));
        assert_eq!(blocked("firefox.exe", "Home / X — Mozilla Firefox", ALL_SITES & !x, &[], None), None);
    }
}
