//! When the welcome tour (tutorial.rs) opens: on first run, a moment after the pet appears, or after
//! Settings > Keys and startup > Replay intro. Once it is over the pet stays quiet for a while, so a
//! random fact does not pop up straight after "All set!".

/// Marker meaning "the tour has been seen".
pub const DONE: u8 = 255;
/// Half-seconds of quiet after the tour.
pub const COOLDOWN: u32 = 240;

/// One half-second. `step` is DONE once the tour was seen; `wait` counts down to the tour opening
/// (or, after it, the quiet). `can_show` is false while something else owns the screen (a reminder,
/// the hub, a fullscreen game, the tour itself). True means: open the tour now.
pub fn due(step: u8, wait: &mut u32, can_show: bool) -> bool {
    if step == DONE {
        *wait = wait.saturating_sub(1);
        return false;
    }
    if !can_show {
        return false; // it simply waits for a better moment
    }
    if *wait > 0 {
        *wait -= 1;
        return false;
    }
    true
}

/// May a random fact appear? Not before or during the tour, and not right after it.
pub fn facts_allowed(step: u8, wait: u32) -> bool {
    step == DONE && wait == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_after_a_moment_and_waits_while_something_else_is_showing() {
        let mut wait = 3;
        assert!(!due(0, &mut wait, false));
        assert_eq!(wait, 3, "nothing used up while blocked");
        assert!(!due(0, &mut wait, true));
        assert!(!due(0, &mut wait, true));
        assert!(!due(0, &mut wait, true));
        assert!(due(0, &mut wait, true));
    }

    #[test]
    fn facts_stay_quiet_until_a_while_after_the_tour() {
        let mut wait = 0;
        assert!(!facts_allowed(0, wait), "not before or during it");
        wait = COOLDOWN;
        let mut quiet = 0;
        while !facts_allowed(DONE, wait) {
            assert!(!due(DONE, &mut wait, true), "a tour seen does not open again by itself");
            quiet += 1;
        }
        assert_eq!(quiet, COOLDOWN);
    }
}
