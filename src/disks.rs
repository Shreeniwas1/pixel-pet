//! It frets when a drive is nearly full. Only the free and total space of each fixed drive is
//! read, every few minutes; nothing on them is looked at.

use crate::prelude::*;

/// Below this share free, a drive is nearly full...
pub(crate) const LOW: u64 = 10;
/// ...but a big drive with this much left is fine all the same.
const ROOMY: u64 = 30 << 30;
/// It has to climb back over this before it is worth a word again.
const OK_AGAIN: u64 = 15;
/// Seconds between looks.
pub(crate) const EVERY: u64 = 300;

/// A drive: its name ("C:" or "/"), bytes free and bytes in all.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Drive {
    pub name: String,
    pub free: u64,
    pub total: u64,
}

impl Drive {
    pub fn percent_free(&self) -> u64 {
        if self.total == 0 { 100 } else { self.free * 100 / self.total }
    }
    fn low(&self) -> bool {
        self.total > 0 && self.percent_free() < LOW && self.free < ROOMY
    }
}

/// Which drives have been told about, so each is told once until it has room again.
#[derive(Default)]
pub(crate) struct Watch {
    told: Vec<String>,
}

impl Watch {
    /// The drives that just became nearly full.
    pub fn look(&mut self, now: &[Drive]) -> Vec<Drive> {
        self.told.retain(|n| now.iter().any(|d| &d.name == n && d.percent_free() < OK_AGAIN));
        let mut news = Vec::new();
        for d in now.iter().filter(|d| d.low()) {
            if !self.told.contains(&d.name) {
                self.told.push(d.name.clone());
                news.push(d.clone());
            }
        }
        news
    }
}

pub(crate) fn text(d: &Drive) -> String {
    let free = downloads::size_text(d.free);
    if d.free < 1 << 30 || d.percent_free() < 3 {
        format!("Drive {} is almost full: only {free} left! Empty the bin or clear out Downloads.", d.name)
    } else {
        format!("Drive {} is getting full: {free} left ({}%). Time for a clear-out?", d.name, d.percent_free())
    }
}

/// Looking at all (system alerts are on).
pub(crate) static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// What there is to say, oldest first.
static NEWS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A sleeping disk can take seconds to answer, so the drives are read on a thread of their own.
pub(crate) fn spawn() {
    std::thread::spawn(|| {
        let mut w = Watch::default();
        std::thread::sleep(Duration::from_secs(60)); // not in the rush of starting up
        loop {
            if ON.load(Relaxed) {
                let news = w.look(&drives());
                let mut n = NEWS.lock().unwrap();
                for d in news {
                    if n.len() < 4 {
                        n.push(text(&d));
                    }
                }
            } else {
                w = Watch::default();
            }
            std::thread::sleep(Duration::from_secs(EVERY));
        }
    });
}

/// Something to say now, if there is.
pub(crate) fn due() -> Option<String> {
    let mut n = NEWS.lock().unwrap();
    (!n.is_empty()).then(|| n.remove(0))
}

/// The fixed drives and how full they are.
#[cfg(windows)]
pub(crate) fn drives() -> Vec<Drive> {
    use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
    const DRIVE_FIXED: u32 = 3;
    let mut out = Vec::new();
    unsafe {
        let mask = GetLogicalDrives();
        for i in 0..26u32 {
            if mask & (1 << i) == 0 {
                continue;
            }
            let name = format!("{}:", (b'A' + i as u8) as char);
            let root = wide(&format!("{name}\\"));
            if GetDriveTypeW(root.as_ptr()) != DRIVE_FIXED {
                continue; // not USB sticks, card readers, network or optical drives
            }
            let (mut free, mut total) = (0u64, 0u64);
            if GetDiskFreeSpaceExW(root.as_ptr(), &mut free, &mut total, null_mut()) != 0 {
                out.push(Drive { name, free, total });
            }
        }
    }
    out
}

/// `df -Pk`: the system disk and the one the home is on.
#[cfg(not(windows))]
pub(crate) fn drives() -> Vec<Drive> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    let Ok(o) = std::process::Command::new("df").args(["-Pk", "/", &home]).output() else { return Vec::new() };
    let mut out: Vec<Drive> = Vec::new();
    for d in from_df(&String::from_utf8_lossy(&o.stdout)) {
        if !out.iter().any(|o| o.total == d.total && o.free == d.free) {
            out.push(d);
        }
    }
    out
}

/// "Filesystem 1024-blocks Used Available Capacity Mounted on" and a line per disk.
#[cfg_attr(windows, allow(dead_code))]
fn from_df(t: &str) -> Vec<Drive> {
    t.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 6 {
                return None;
            }
            let total = f[1].parse::<u64>().ok()? * 1024;
            let free = f[3].parse::<u64>().ok()? * 1024;
            Some(Drive { name: f[5..].join(" "), free, total })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    fn d(name: &str, free: u64, total: u64) -> Drive {
        Drive { name: name.into(), free, total }
    }

    #[test]
    fn a_nearly_full_drive_is_told_once_until_it_has_room_again() {
        let mut w = Watch::default();
        assert!(w.look(&[d("C:", 100 * GB, 500 * GB)]).is_empty());
        assert_eq!(w.look(&[d("C:", 20 * GB, 500 * GB)]), vec![d("C:", 20 * GB, 500 * GB)]);
        assert!(w.look(&[d("C:", 15 * GB, 500 * GB)]).is_empty(), "only once");
        assert!(w.look(&[d("C:", 60 * GB, 500 * GB)]).is_empty(), "12% is not enough room to forget");
        assert!(w.look(&[d("C:", 20 * GB, 500 * GB)]).is_empty());
        w.look(&[d("C:", 100 * GB, 500 * GB)]);
        assert_eq!(w.look(&[d("C:", 20 * GB, 500 * GB)]).len(), 1, "cleared out and filled again");
    }

    #[test]
    fn a_big_drive_with_plenty_left_and_an_empty_one_are_fine() {
        let mut w = Watch::default();
        assert!(w.look(&[d("D:", 200 * GB, 4000 * GB)]).is_empty(), "5% of 4 TB is still 200 GB");
        assert!(w.look(&[d("E:", 0, 0)]).is_empty());
        assert_eq!(w.look(&[d("D:", 20 * GB, 4000 * GB), d("C:", 5 * GB, 250 * GB)]).len(), 2);
    }

    #[test]
    fn a_drive_taken_away_is_news_when_it_comes_back_full() {
        let mut w = Watch::default();
        assert_eq!(w.look(&[d("F:", GB, 64 * GB)]).len(), 1);
        w.look(&[]);
        assert_eq!(w.look(&[d("F:", GB, 64 * GB)]).len(), 1);
    }

    #[test]
    fn the_words_say_how_bad_it_is() {
        assert_eq!(text(&d("C:", 40 * GB, 500 * GB)), "Drive C: is getting full: 40.0 GB left (8%). Time for a clear-out?");
        assert!(text(&d("C:", 500 << 20, 500 * GB)).starts_with("Drive C: is almost full: only 500 MB left!"));
    }

    #[test]
    fn df_is_read() {
        let t = "Filesystem     1024-blocks      Used Available Capacity Mounted on\n/dev/nvme0n1p2   491134216 452000000  14000000      97% /\n/dev/sdb1 1000 10 990 1% /media/my disk\n";
        assert_eq!(from_df(t), vec![d("/", 14000000 * 1024, 491134216 * 1024), d("/media/my disk", 990 * 1024, 1000 * 1024)]);
        assert!(from_df("junk").is_empty());
    }
}
