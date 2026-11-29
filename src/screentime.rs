//! Screen time: which programs were in front, and for how long, while someone was at the PC.
//! Only program names are counted, never window titles, and it is all kept in one file on this
//! computer. Switching it off forgets it.

/// Days kept.
pub(crate) const KEEP: u32 = 30;
/// Away from the keyboard and mouse for longer than this, and nobody is watching the screen.
pub(crate) const IDLE: u64 = 120;
/// Programs shown in the stats window.
pub(crate) const TOP: usize = 5;

/// Seconds per program per day (days since 1970).
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Usage {
    days: Vec<(u32, Vec<(String, u32)>)>,
}

/// The program's file name ("chrome.exe" from a whole path), or None for nothing worth counting.
pub(crate) fn program(path: &str) -> Option<String> {
    let exe = path.rsplit(['\\', '/']).next().unwrap_or("").trim();
    // the lock screen, and the parts of Windows that only show for a moment
    const NOT: [&str; 5] = ["lockapp.exe", "searchhost.exe", "shellexperiencehost.exe", "startmenuexperiencehost.exe", "searchapp.exe"];
    (!exe.is_empty() && !exe.contains(['\t', '\n']) && !NOT.iter().any(|n| exe.eq_ignore_ascii_case(n))).then(|| exe.to_string())
}

/// How a program is shown: the well-known ones by their usual names.
pub(crate) fn name(exe: &str) -> String {
    let stem = exe.strip_suffix(".exe").or_else(|| exe.strip_suffix(".EXE")).unwrap_or(exe);
    const KNOWN: [(&str, &str); 14] = [
        ("chrome", "Chrome"),
        ("msedge", "Edge"),
        ("firefox", "Firefox"),
        ("code", "VS Code"),
        ("windowsterminal", "Terminal"),
        ("explorer", "Explorer"),
        ("winword", "Word"),
        ("excel", "Excel"),
        ("powerpnt", "PowerPoint"),
        ("outlook", "Outlook"),
        ("ms-teams", "Teams"),
        ("devenv", "Visual Studio"),
        ("applicationframehost", "Windows apps"),
        ("olk", "Outlook"),
    ];
    KNOWN.iter().find(|(k, _)| stem.eq_ignore_ascii_case(k)).map_or(stem.to_string(), |(_, n)| n.to_string())
}

impl Usage {
    pub const fn new() -> Usage {
        Usage { days: Vec::new() }
    }

    /// `secs` more of `exe` in front on `day`.
    pub fn add(&mut self, day: u32, exe: &str, secs: u32) {
        if secs == 0 || exe.is_empty() {
            return;
        }
        let at = match self.days.iter().position(|(d, _)| *d == day) {
            Some(i) => i,
            None => {
                self.days.retain(|(d, _)| *d + KEEP > day);
                self.days.push((day, Vec::new()));
                self.days.sort_by_key(|(d, _)| *d); // the clock may have been put back
                self.days.iter().position(|(d, _)| *d == day).unwrap()
            }
        };
        let apps = &mut self.days[at].1;
        match apps.iter_mut().find(|(e, _)| e.eq_ignore_ascii_case(exe)) {
            Some((_, s)) => *s += secs,
            None => apps.push((exe.to_string(), secs)),
        }
    }

    /// The `n` days up to `day`: each program's seconds in all, most first.
    pub fn top(&self, day: u32, n: u32) -> Vec<(String, u32)> {
        let mut sum: Vec<(String, u32)> = Vec::new();
        for (_, apps) in self.days.iter().filter(|(d, _)| *d <= day && *d + n > day) {
            for (e, s) in apps {
                match sum.iter_mut().find(|(x, _)| x.eq_ignore_ascii_case(e)) {
                    Some((_, t)) => *t += s,
                    None => sum.push((e.clone(), *s)),
                }
            }
        }
        sum.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        sum
    }

    /// Seconds in all over the `n` days up to `day`, and on how many of them the PC was used.
    pub fn total(&self, day: u32, n: u32) -> (u32, u32) {
        let mut t = (0, 0);
        for (_, apps) in self.days.iter().filter(|(d, _)| *d <= day && *d + n > day) {
            let s: u32 = apps.iter().map(|a| a.1).sum();
            if s > 0 {
                t = (t.0 + s, t.1 + 1);
            }
        }
        t
    }

    /// One line per program per day: day, seconds, program.
    pub fn to_text(&self) -> String {
        let mut t = String::new();
        for (d, apps) in &self.days {
            for (e, s) in apps {
                t.push_str(&format!("{d}\t{s}\t{e}\n"));
            }
        }
        t
    }

    pub fn from_text(t: &str) -> Usage {
        let mut u = Usage::default();
        let mut lines: Vec<(u32, u32, &str)> = t
            .lines()
            .filter_map(|l| {
                let mut f = l.splitn(3, '\t');
                Some((f.next()?.parse().ok()?, f.next()?.parse().ok()?, f.next().filter(|e| !e.is_empty())?))
            })
            .collect();
        lines.sort_by_key(|l| l.0);
        let newest = lines.last().map_or(0, |l| l.0);
        for (d, s, e) in lines.into_iter().filter(|l| l.0 + KEEP > newest) {
            u.add(d, e, s);
        }
        u
    }
}

/// "3H 05M", "12M", "40S".
pub(crate) fn clock(secs: u32) -> String {
    match secs {
        s if s >= 3600 => format!("{}H {:02}M", s / 3600, s / 60 % 60),
        s if s >= 60 => format!("{}M", s / 60),
        s => format!("{s}S"),
    }
}

/// Where it is kept.
pub(crate) fn path() -> Option<std::path::PathBuf> {
    crate::store::data_path("pixel-pet-apps.txt")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_adds_up_per_program_and_per_day() {
        let mut u = Usage::default();
        u.add(100, "chrome.exe", 60);
        u.add(100, "Code.exe", 30);
        u.add(100, "CHROME.EXE", 40);
        u.add(101, "Code.exe", 500);
        assert_eq!(u.top(100, 1), vec![("chrome.exe".to_string(), 100), ("Code.exe".to_string(), 30)]);
        assert_eq!(u.top(101, 1), vec![("Code.exe".to_string(), 500)]);
        assert_eq!(u.top(101, 7)[0], ("Code.exe".to_string(), 530));
        assert_eq!(u.total(101, 7), (630, 2));
        assert_eq!(u.total(150, 7), (0, 0));
    }

    #[test]
    fn only_thirty_days_are_kept() {
        let mut u = Usage::default();
        for d in 0..60 {
            u.add(d, "a.exe", 10);
        }
        assert_eq!(u.days.len(), KEEP as usize);
        assert_eq!(u.total(59, 60), (KEEP * 10, KEEP));
    }

    #[test]
    fn it_is_read_back_as_it_was_written() {
        let mut u = Usage::default();
        u.add(200, "My Game.exe", 3600);
        u.add(201, "chrome.exe", 7);
        let back = Usage::from_text(&u.to_text());
        assert_eq!(back, u);
        assert_eq!(Usage::from_text("junk\n5\tx\ty\n\n"), Usage::default());
        // old days are dropped when read, too
        assert_eq!(Usage::from_text("1\t9\ta.exe\n100\t9\tb.exe\n").total(100, 100), (9, 1));
    }

    #[test]
    fn programs_have_their_usual_names() {
        assert_eq!(program("C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe").as_deref(), Some("chrome.exe"));
        assert_eq!(program("/usr/bin/firefox").as_deref(), Some("firefox"));
        assert_eq!(program("C:\\Windows\\SystemApps\\LockApp.exe"), None);
        assert_eq!(program(""), None);
        assert_eq!(name("Code.exe"), "VS Code");
        assert_eq!(name("WindowsTerminal.exe"), "Terminal");
        assert_eq!(name("Discord.exe"), "Discord");
        assert_eq!(name("firefox"), "Firefox");
        assert_eq!((clock(3900), clock(720), clock(40)), ("1H 05M".to_string(), "12M".to_string(), "40S".to_string()));
    }
}
