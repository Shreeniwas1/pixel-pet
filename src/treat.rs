//! Food let go at the mouse pointer (Ctrl+Alt+E): it falls from there in a little window of its own,
//! so it can be anywhere on the screen, and the pet runs over and eats it. The food itself (where it
//! is, how it falls, when it is eaten) is the pet's `Meal`; this only shows it.

use crate::prelude::*;

static WND: AtomicIsize = AtomicIsize::new(0);
/// What is drawn now: (food, pixel size), to repaint only when that changes.
static SHOWN: Mutex<(usize, i32)> = Mutex::new((usize::MAX, 0));

pub(crate) unsafe fn register(hinst: HINSTANCE) {
    let class = wide("PixelTreatWnd");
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

/// The pixel size of the food at this age: it pops out a size too big, then settles.
pub(crate) fn pop(fp: i32, age: f32) -> i32 {
    if age < 0.05 {
        (fp - 1).max(1)
    } else if age < body::HANG + 0.06 {
        fp + 1
    } else {
        fp
    }
}

/// The window's size for food drawn at pixel size `fp` (room for the largest food at its pop).
fn size(fp: i32) -> (i32, i32) {
    (9 * (fp + 1), 8 * (fp + 1))
}

/// 30 times a second, from the pet's timer: show the food where it is, or hide the window.
pub(crate) unsafe fn step(pet: HWND) {
    let (meal, fp) = {
        let s = ST.lock().unwrap();
        (s.body.meal.filter(|m| m.out), (geo(&s).px * 2 / 3).max(2))
    };
    let show = meal.is_some() && IsWindowVisible(pet) != 0;
    let mut w = WND.load(Relaxed) as HWND;
    if !show {
        if !w.is_null() && IsWindowVisible(w) != 0 {
            ShowWindow(w, SW_HIDE);
            *SHOWN.lock().unwrap() = (usize::MAX, 0);
        }
        return;
    }
    let m = meal.unwrap();
    if w.is_null() {
        // click-through: it must never catch the click meant for the window underneath
        w = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
            wide("PixelTreatWnd").as_ptr(),
            wide("Pixel Pet - Treat").as_ptr(),
            WS_POPUP,
            0, 0, 10, 10,
            null_mut(), null_mut(), GetModuleHandleW(null()), null(),
        );
        SetLayeredWindowAttributes(w, KEY, 0, LWA_COLORKEY);
        WND.store(w as isize, Relaxed);
    }
    let (ww, wh) = size(fp);
    let p = pop(fp, m.age);
    let (x, y) = (m.x.round() as i32 - ww / 2, m.y.round() as i32 - wh);
    SetWindowPos(w, HWND_TOPMOST, x, y, ww, wh, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    let mut shown = SHOWN.lock().unwrap();
    if *shown != (m.food, p) {
        *shown = (m.food, p);
        drop(shown);
        InvalidateRect(w, null(), 0);
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let (food, p) = *SHOWN.lock().unwrap();
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            // a popup without a frame: its window is all client (and the port has GetWindowRect)
            let mut wr: RECT = zeroed();
            GetWindowRect(hwnd, &mut wr);
            let r = RECT { left: 0, top: 0, right: wr.right - wr.left, bottom: wr.bottom - wr.top };
            fill(dc, 0, 0, r.right, r.bottom, KEY);
            if let Some(f) = FOODS.get(food) {
                // standing on the bottom edge, in the middle
                let (fw, fh) = (f.grid[0].len() as i32 * p, f.grid.len() as i32 * p);
                sprite(dc, f.grid, (r.right - fw) / 2, r.bottom - fh, p, &pet_color);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_pops_out_then_settles_at_its_own_size() {
        assert!(pop(3, 0.0) < 3);
        assert!(pop(3, 0.1) > 3);
        assert_eq!(pop(3, 1.0), 3);
        assert_eq!(pop(2, 0.0), 1);
    }

    #[test]
    fn every_food_fits_its_window_even_at_its_pop() {
        for fp in 2..8 {
            let (w, h) = size(fp);
            for f in FOODS.iter() {
                assert!(f.grid[0].len() as i32 * (fp + 1) <= w && f.grid.len() as i32 * (fp + 1) <= h, "{}", f.name);
            }
        }
    }
}
