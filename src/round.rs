//! What happened in one focus round, for the few words the pet says when it is over: how long it
//! was, which programs were in front, and how often it had to nudge or block. Kept in memory for
//! the round only.

/// The programs in front during a round, and how often the pet stepped in.
#[derive(Default)]
pub(crate) struct Round {
    apps: Vec<(String, u32)>, // program, seconds in front
    pub blocks: u32,          // times a blocked site or app was covered
}

impl Round {
    pub const fn new() -> Round {
        Round { apps: Vec::new(), blocks: 0 }
    }

    /// `secs` more with `app` in front.
    pub fn add(&mut self, app: &str, secs: u32) {
        if app.is_empty() || secs == 0 {
            return;
        }
        if let Some((_, s)) = self.apps.iter_mut().find(|(a, _)| a.eq_ignore_ascii_case(app)) {
            *s += secs;
        } else if self.apps.len() < 64 {
            self.apps.push((app.to_string(), secs));
        }
    }

    /// The programs that had most of the time, most first, in whole minutes (at least one).
    pub fn top(&self, n: usize) -> Vec<(String, u32)> {
        let mut a: Vec<(String, u32)> = self.apps.iter().filter(|(_, s)| *s >= 30).cloned().collect();
        a.sort_by(|x, y| y.1.cmp(&x.1));
        a.into_iter().take(n).map(|(name, s)| (name, (s + 30) / 60)).map(|(n, m)| (n, m.max(1))).collect()
    }

    /// What the pet says when a round of `mins` minutes is done, after `nudges` nudges.
    pub fn summary(&self, mins: u32, nudges: u32) -> String {
        let top = self.top(2);
        let mut out = format!("Round done: {mins} min.");
        match &top[..] {
            [] => {}
            [(a, m)] => out += &format!(" All {a} ({m} min)."),
            [(a, m), (b, n)] => out += &format!(" Mostly {a} ({m} min), then {b} ({n} min)."),
            _ => unreachable!(),
        }
        let times = |n: u32, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
        out += &match (nudges, self.blocks) {
            (0, 0) => " Not one distraction. Brilliant!".to_string(),
            (n, 0) => format!(" {}.", times(n, "nudge")),
            (0, b) => format!(" {} blocked.", times(b, "distraction")),
            (n, b) => format!(" {}, {} blocked.", times(n, "nudge"), times(b, "distraction")),
        };
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_names_where_the_time_went_and_the_distractions() {
        let mut r = Round::new();
        r.add("Code", 18 * 60);
        r.add("msedge", 5 * 60);
        r.add("code", 60);
        r.add("Spotify", 10); // a glance does not count
        assert_eq!(r.top(3), vec![("Code".to_string(), 19), ("msedge".to_string(), 5)]);
        assert_eq!(r.summary(25, 0), "Round done: 25 min. Mostly Code (19 min), then msedge (5 min). Not one distraction. Brilliant!");
        r.blocks = 2;
        assert_eq!(r.summary(25, 1), "Round done: 25 min. Mostly Code (19 min), then msedge (5 min). 1 nudge, 2 distractions blocked.");
    }

    #[test]
    fn a_round_with_one_program_or_none_reads_well() {
        let mut r = Round::new();
        assert_eq!(r.summary(15, 3), "Round done: 15 min. 3 nudges.");
        r.add("Word", 900);
        r.blocks = 1;
        assert_eq!(r.summary(15, 0), "Round done: 15 min. All Word (15 min). 1 distraction blocked.");
    }
}
