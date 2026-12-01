//! A gentle word when a focus round drifts off to YouTube, Reddit and the like. Only the name of
//! the program in front and its window title are compared with a list, as for hiding for films;
//! nothing is kept.

/// Sites that pull you away, as their names show in a browser's title: (what to look for, name).
pub(crate) const SITES: [(&str, &str); 14] = [
    ("youtube", "YouTube"),
    ("reddit", "Reddit"),
    ("instagram", "Instagram"),
    ("facebook", "Facebook"),
    ("tiktok", "TikTok"),
    ("twitch", "Twitch"),
    ("netflix", "Netflix"),
    ("twitter", "X"),
    ("9gag", "9GAG"),
    ("pinterest", "Pinterest"),
    ("prime video", "Prime Video"),
    ("hotstar", "Hotstar"),
    ("crunchyroll", "Crunchyroll"),
    ("tumblr", "Tumblr"),
];

/// Seconds on a distraction before the pet says anything: a quick look is fine.
pub(crate) const GRACE: u32 = 20;
/// Seconds before it says it again.
pub(crate) const COOL: u32 = 180;

/// What in front of the user pulls them away, if anything: one of the sites in a browser, or a
/// program on their own list.
pub(crate) fn distraction(exe: &str, title: &str, own: &[String]) -> Option<String> {
    // a browser as a whole is not a distraction (work happens in it too): only the sites are
    if !crate::rules::is_browser(exe) && crate::rules::is_listed(own, exe) {
        let name = exe.rsplit_once('.').map_or(exe, |(n, _)| n);
        return Some(name.to_string());
    }
    if !crate::rules::is_browser(exe) {
        return None;
    }
    let t = title.to_lowercase();
    // X's pages end in " / X", before the browser's own name
    if t.ends_with(" / x") || t.contains(" / x - ") || t.contains(" / x \u{2014} ") {
        return Some("X".to_string());
    }
    SITES.iter().find(|(key, _)| t.contains(key)).map(|(_, name)| name.to_string())
}

/// Counts the seconds spent away during a focus round.
pub(crate) struct Nudge {
    away: u32,
    cool: u32,
    /// Nudges in this round, so the words change.
    pub said: u32,
}

impl Nudge {
    pub const fn new() -> Nudge {
        Nudge { away: 0, cool: 0, said: 0 }
    }

    /// Once a second: is a focus round running, and what is distracting, if anything.
    /// Returns what to name when it is time for a word.
    pub fn tick(&mut self, focusing: bool, now: Option<String>) -> Option<String> {
        if !focusing {
            *self = Nudge::new();
            return None;
        }
        self.cool = self.cool.saturating_sub(1);
        let Some(name) = now else {
            self.away = 0;
            return None;
        };
        self.away += 1;
        if self.away < GRACE || self.cool > 0 {
            return None;
        }
        self.away = 0;
        self.cool = COOL;
        self.said += 1;
        Some(name)
    }
}

/// What the pet says: `mins` of the round are left.
pub(crate) fn text(name: &str, mins: u64, said: u32) -> String {
    let left = if mins <= 1 { "a minute".to_string() } else { format!("{mins} minutes") };
    match said % 3 {
        1 => format!("Psst... {name} can wait. Only {left} of focus to go!"),
        2 => format!("Back to it? {name} will still be there in {left}."),
        _ => format!("We were focusing! {left} left, you've got this."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distracting_sites_are_found_in_browsers_only() {
        assert_eq!(distraction("chrome.exe", "lofi beats - YouTube - Google Chrome", &[]).as_deref(), Some("YouTube"));
        assert_eq!(distraction("firefox.exe", "r/rust - Reddit — Mozilla Firefox", &[]).as_deref(), Some("Reddit"));
        assert_eq!(distraction("msedge.exe", "Home / X - Profile 1 - Microsoft\u{200b} Edge", &[]).as_deref(), Some("X"));
        assert_eq!(distraction("chrome.exe", "Home / X", &[]).as_deref(), Some("X"));
        assert_eq!(distraction("chrome.exe", "docs.rs - Google Chrome", &[]), None);
        assert_eq!(distraction("chrome.exe", "Inbox / Xero - Google Chrome", &[]), None);
        assert_eq!(distraction("Code.exe", "youtube-dl.py - Visual Studio Code", &[]), None);
    }

    #[test]
    fn programs_on_the_list_are_distractions_too() {
        let own = vec!["Discord.exe".to_string()];
        assert_eq!(distraction("discord.EXE", "#general", &own).as_deref(), Some("discord"));
        assert_eq!(distraction("Code.exe", "main.rs", &own), None);
        // a browser on the list is not a distraction by itself, only its distracting sites are
        let edge = vec!["msedge.exe".to_string()];
        assert_eq!(distraction("msedge.exe", "LeetCode - Microsoft Edge", &edge), None);
        assert_eq!(distraction("msedge.exe", "Reddit - Microsoft Edge", &edge).as_deref(), Some("Reddit"));
    }

    #[test]
    fn a_quick_look_is_fine_and_a_long_one_gets_a_word_now_and_then() {
        let mut n = Nudge::new();
        let yt = || Some("YouTube".to_string());
        for _ in 0..GRACE - 1 {
            assert_eq!(n.tick(true, yt()), None);
        }
        assert_eq!(n.tick(false, None), None); // the round ended: start over
        for _ in 0..GRACE - 1 {
            assert_eq!(n.tick(true, yt()), None);
        }
        assert_eq!(n.tick(true, None), None); // back to work for a moment
        let said: Vec<u32> = (0..COOL * 2).filter(|_| n.tick(true, yt()).is_some()).collect();
        assert_eq!(said.len(), 2, "after {GRACE}s, then not again for {COOL}s");
        assert_eq!(n.said, 2);
        // outside focus rounds it never speaks
        let mut idle = Nudge::new();
        assert!((0..1000).all(|_| idle.tick(false, yt()).is_none()));
    }

    #[test]
    fn the_words_change_and_count_down() {
        assert_eq!(text("YouTube", 14, 1), "Psst... YouTube can wait. Only 14 minutes of focus to go!");
        assert_eq!(text("Reddit", 1, 2), "Back to it? Reddit will still be there in a minute.");
        assert!(text("X", 5, 3).starts_with("We were focusing!"));
    }
}
